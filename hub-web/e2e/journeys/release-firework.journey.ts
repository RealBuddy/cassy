import rose from "../../fixtures/solved-rose.json" with { type: "json" };
import type { SolvedTheme } from "../../src/theme";
import { test, expect, journeyPart } from "./journey";
import { SUPERVISOR, ThemeDouble } from "./theme-double";
import { ATLAS, STUDIO } from "./world";

test("HUB-J3 the first visit and later releases each celebrate once", journeyPart, async ({ page, journey }) => {
  const versions = { atlas: "3.87.0", studio: "3.86.0" };
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await journey.hub({ machines: [ATLAS, STUDIO], paired: [ATLAS.id, STUDIO.id], versions });
  await page.addInitScript(() => {
    let seen = 0;
    new MutationObserver(records => {
      for (const record of records) for (const node of record.addedNodes) {
        if (node instanceof HTMLElement && node.dataset.testid === "release-firework") {
          document.documentElement.dataset.observedFireworks = String(++seen);
        }
      }
    }).observe(document, { childList: true, subtree: true });
  });

  const connected = () => expect(page.getByTestId("pairing-dot")).toHaveClass(/\bconnected\b/);
  const openMachines = async () => {
    await connected();
    await page.locator("#paired-machines-toggle").click();
  };
  const seen = () => page.evaluate(() => Number(document.documentElement.dataset.observedFireworks ?? 0));
  const readVersion = async (machine: keyof typeof versions) => {
    const row = page.locator("#paired-machines-dialog").locator(`[data-machine-id="${machine}"]`);
    await expect(row.getByTestId("paired-machine-runtime")).toContainText(versions[machine]);
    await page.evaluate(() => navigator.locks.request("commander.release-firework", () => {}));
  };
  const upgrade = async (machine: keyof typeof versions, version: string) => {
    await connected();
    versions[machine] = version;
    await page.evaluate((host) => {
      (window as unknown as { __journeyResetEvents: (host: string) => void }).__journeyResetEvents(host);
    }, `${machine}.test`);
    await readVersion(machine);
  };

  await journey.open();
  await openMachines();
  await readVersion("atlas");
  await readVersion("studio");
  expect(await seen()).toBe(1);
  await expect(page.getByTestId("release-firework")).toHaveCount(0);

  await page.reload();
  await openMachines();
  await readVersion("atlas");
  await readVersion("studio");
  expect(await seen()).toBe(0);

  await upgrade("atlas", "3.88.0");
  expect(await seen()).toBe(1);
  await upgrade("studio", "3.88.0");
  expect(await seen()).toBe(1);

  await upgrade("studio", "3.89.0");
  expect(await seen()).toBe(2);
  await expect(page.getByTestId("release-firework")).toHaveCount(0);

  await page.emulateMedia({ reducedMotion: "reduce" });
  await upgrade("atlas", "3.90.0");
  expect(await seen()).toBe(2);
});

test("HUB-J3 the firework demo follows the active theme on desktop and phone", journeyPart, async ({ page, journey }, testInfo) => {
  const theme = new ThemeDouble(ATLAS.id);
  await journey.hub({ machines: [ATLAS], paired: [ATLAS.id], theme });
  await journey.open();
  await expect(page.getByTestId("pairing-dot")).toHaveClass(/\bconnected\b/);

  const root = page.locator("html");
  const firework = page.getByTestId("release-firework");
  for (const appearance of ["default", "rose"] as const) {
    if (appearance === "rose") {
      theme.agentSets(rose as SolvedTheme, SUPERVISOR);
      await expect(root).toHaveAttribute("data-theme", "custom");
    }
    for (const [device, width, height] of [["desktop", 1280, 800], ["phone", 390, 844]] as const) {
      await page.setViewportSize({ width, height });
      for (const colorScheme of ["light", "dark"] as const) {
        await page.emulateMedia({ colorScheme });
        await page.goto("?celebrate=1");
        const effects = await firework.evaluate(overlay => {
          const animations = overlay.getAnimations({ subtree: true });
          for (const animation of animations) {
            animation.pause();
            animation.currentTime = 1250;
          }
          return animations.length;
        });
        expect(effects).toBeGreaterThan(0);
        await expect(root).toHaveAttribute("data-scheme", colorScheme);
        if (appearance === "rose") await expect(root).toHaveAttribute("data-theme", "custom");
        else await expect(root).not.toHaveAttribute("data-theme");
        await expect(firework).toHaveCSS("pointer-events", "none");
        await page.screenshot({ path: testInfo.outputPath(`release-firework-${device}-${appearance}-${colorScheme}.png`) });
      }
    }
  }
});
