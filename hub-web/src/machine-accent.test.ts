import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { MACHINE_ACCENT_BASE, MACHINE_ACCENT_COUNT, MACHINE_ACCENT_STORAGE_KEY, assignMachineAccents, fnv1a32, jumpConsistentHash, machineAccentClass, machineAccentIndex, machineMonogram, setMachineAccentFleet, storageAccentStore } from "./machine-accent";

describe("machine accent assignment", () => {
  it("is deterministic and stays inside the generated set", () => {
    for (const id of ["atlas-linux", "studio-mac", "bench-1", "", "🦀", "a-very-long-machine-identifier-0123456789"]) {
      const index = machineAccentIndex(id);
      expect(index).toBe(machineAccentIndex(id));
      expect(index).toBeGreaterThanOrEqual(0);
      expect(index).toBeLessThan(MACHINE_ACCENT_COUNT);
      expect(machineAccentClass(id)).toBe(`machine-accent-${index}`);
    }
    expect(fnv1a32("")).toBe(0x811c9dc5);
    expect(fnv1a32("a")).toBe(0xe40c292c);
  });

  it("pins the fixture machines to three distinct accents in design order", () => {
    expect([machineAccentIndex("atlas-linux"), machineAccentIndex("studio-mac"), machineAccentIndex("bench-1")]).toEqual([0, 1, 2]);
  });

  it("keeps every machine's accent when a fourth set is appended", () => {
    const ids = Array.from({ length: 2000 }, (_, index) => `machine-${index}`);
    let moved = 0;
    for (const id of ids) {
      const before = machineAccentIndex(id, MACHINE_ACCENT_COUNT);
      const after = machineAccentIndex(id, MACHINE_ACCENT_COUNT + 1);
      if (after !== before) { moved += 1; expect(after).toBe(MACHINE_ACCENT_COUNT); }
    }
    // Roughly 1/(N+1) of ids move, all of them into the new bucket only.
    expect(moved).toBeGreaterThan(ids.length / 8);
    expect(moved).toBeLessThan(ids.length / 2);
    expect(() => jumpConsistentHash(1, 0)).toThrow(RangeError);
  });

  it("gives a paired fleet distinct accents while any is free (journey F16)", () => {
    // The journey world's two machines hash to the same accent on their own.
    expect(machineAccentIndex("atlas")).toBe(machineAccentIndex("studio"));
    const pair = assignMachineAccents(["studio", "atlas"]);
    expect(pair.get("atlas")).toBe(machineAccentIndex("atlas"));
    expect(pair.get("studio")).not.toBe(pair.get("atlas"));
    // Order-independent: the same fleet gets the same colours on every device.
    expect(assignMachineAccents(["atlas", "studio"])).toEqual(pair);
    // A fleet no larger than the set never repeats; a larger one spreads evenly.
    for (let size = 1; size <= 3 * MACHINE_ACCENT_COUNT; size += 1) {
      const fleet = assignMachineAccents(Array.from({ length: size }, (_, index) => `machine-${index}`));
      const counts = new Array<number>(MACHINE_ACCENT_COUNT).fill(0);
      for (const index of fleet.values()) counts[index] += 1;
      expect(Math.max(...counts) - Math.min(...counts), `fleet of ${size}: ${counts}`).toBeLessThanOrEqual(1);
    }
    // A single machine keeps its hashed accent.
    expect(assignMachineAccents(["bench-1"]).get("bench-1")).toBe(machineAccentIndex("bench-1"));
  });

  it("colours rows from the registered fleet, falling back to the hash for strangers", () => {
    setMachineAccentFleet(["atlas", "studio"]);
    try {
      expect(machineAccentClass("atlas")).not.toBe(machineAccentClass("studio"));
      expect(machineAccentClass("elsewhere")).toBe(`machine-accent-${machineAccentIndex("elsewhere")}`);
    } finally {
      setMachineAccentFleet([]);
    }
  });

  it("keeps a machine's stored accent when another machine pairs or leaves (cas-50a7)", () => {
    // Without storage, pairing "alpha" (sorts first, hashes to atlas's accent) re-colours both.
    const before = assignMachineAccents(["atlas", "studio"]);
    const naive = assignMachineAccents(["alpha", "atlas", "studio"]);
    expect([naive.get("atlas"), naive.get("studio")]).not.toEqual([before.get("atlas"), before.get("studio")]);
    // With the accents stored when atlas and studio paired, they keep them.
    const kept = assignMachineAccents(["alpha", "atlas", "studio"], MACHINE_ACCENT_COUNT, before);
    expect(kept.get("atlas")).toBe(before.get("atlas"));
    expect(kept.get("studio")).toBe(before.get("studio"));
    expect(new Set(kept.values()).size).toBe(3);
    // Removing one leaves the other alone.
    const after = assignMachineAccents(["studio"], MACHINE_ACCENT_COUNT, kept);
    expect(after.get("studio")).toBe(before.get("studio"));
    // A stored accent another member now holds (removed, colour reused, re-paired) is reassigned, not duplicated.
    const clash = assignMachineAccents(["atlas", "zed"], MACHINE_ACCENT_COUNT, new Map([["atlas", 1], ["zed", 1]]));
    expect(clash.get("atlas")).toBe(1);
    expect(clash.get("zed")).not.toBe(1);
    // Out-of-range or non-integer entries are ignored.
    expect(assignMachineAccents(["bench-1"], MACHINE_ACCENT_COUNT, new Map([["bench-1", 99]])).get("bench-1")).toBe(machineAccentIndex("bench-1"));
  });

  it("gives a fleet of up to three exactly the colours it had, and a fourth and fifth machine the appended accents", () => {
    // The pre-cas-50a7 rule over the base set, reproduced for comparison.
    const legacy = (ids: string[]) => {
      const uses = new Array<number>(MACHINE_ACCENT_BASE).fill(0); const out = new Map<string, number>();
      for (const id of [...new Set(ids)].sort()) { const least = Math.min(...uses); let index = machineAccentIndex(id); while (uses[index] !== least) index = (index + 1) % MACHINE_ACCENT_BASE; uses[index] += 1; out.set(id, index); }
      return out;
    };
    for (let trial = 0; trial < 200; trial += 1) {
      const ids = Array.from({ length: 1 + (trial % MACHINE_ACCENT_BASE) }, (_, index) => `m-${trial}-${index}`);
      expect(assignMachineAccents(ids)).toEqual(legacy(ids));
    }
    const five = assignMachineAccents(["atlas-linux", "studio-mac", "bench-1", "forge", "vega"]);
    expect(new Set(five.values()).size).toBe(5);
    expect([...five.values()].filter((index) => index >= MACHINE_ACCENT_BASE).sort()).toEqual([3, 4]);
  });

  it("records each machine's accent in storage the first time it is seen", () => {
    const data = new Map<string, string>();
    const storage = { getItem: (key: string) => data.get(key) ?? null, setItem: (key: string, value: string) => { data.set(key, value); } };
    try {
      setMachineAccentFleet(["atlas", "studio"], storageAccentStore(storage));
      const first = JSON.parse(data.get(MACHINE_ACCENT_STORAGE_KEY)!);
      const atlas = machineAccentClass("atlas"); const studio = machineAccentClass("studio");
      // A fresh page (new store over the same storage) pairs "alpha": the others keep their colours.
      setMachineAccentFleet(["alpha", "atlas", "studio"], storageAccentStore(storage));
      expect(machineAccentClass("atlas")).toBe(atlas);
      expect(machineAccentClass("studio")).toBe(studio);
      expect(machineAccentClass("alpha")).not.toBe(atlas);
      expect(machineAccentClass("alpha")).not.toBe(studio);
      expect(JSON.parse(data.get(MACHINE_ACCENT_STORAGE_KEY)!)).toMatchObject(first);
      // Unreadable storage degrades to hashing, never throws.
      data.set(MACHINE_ACCENT_STORAGE_KEY, "not json");
      expect(() => setMachineAccentFleet(["atlas"], storageAccentStore(storage))).not.toThrow();
      expect(() => setMachineAccentFleet(["atlas"], storageAccentStore({ getItem: () => { throw new Error("denied"); }, setItem: () => { throw new Error("denied"); } }))).not.toThrow();
    } finally {
      setMachineAccentFleet([]);
    }
  });

  it("takes the monogram from the first letter or digit", () => {
    expect(machineMonogram("Atlas · Linux")).toBe("A");
    expect(machineMonogram("  studio mac")).toBe("S");
    expect(machineMonogram("7th floor")).toBe("7");
    expect(machineMonogram("· ")).toBe("?");
  });
});

describe("selected and active states carry a >= 3:1 edge cue (WCAG 1.4.11, cas-08b4)", () => {
  const css = readFileSync(fileURLToPath(new URL("./styles.css", import.meta.url)), "utf8");

  it("draws an accent edge bar on the selected conversation row", () => {
    expect(css).toContain('.conversation-row[aria-current="true"]::before { content: ""; position: absolute;');
    expect(css).toMatch(/\.conversation-row\[aria-current="true"\]::before \{[^}]*background: var\(--accent\);/);
    expect(css).toContain(".conversation-row { position: relative;");
  });
});
