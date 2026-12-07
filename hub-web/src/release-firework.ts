import { isNewerRelease, stableReleaseVersion } from "./machine-version";
import "./release-firework.css";

const STORAGE_PREFIX = "commander.release-firework";
const COLORS = ["var(--color-action)", "var(--firework-gold)", "var(--firework-coral)", "var(--firework-cyan)", "var(--state-ok)", "var(--color-action)"];
const SPREAD = [1.12, 0.65, 0.92, 0.51, 1, 0.76, 0.86];
const SPARK_COUNT = 32;

export class ReleaseFirework {
  private memory = new Map<string, string>();

  observe(machineId: string, reportedVersion: string | undefined): void {
    const version = stableReleaseVersion(reportedVersion);
    if (!version) return;

    const record = () => {
      const machineKey = `${STORAGE_PREFIX}.machine.${machineId}`;
      const previous = stableReleaseVersion(this.read(machineKey));
      if (previous && !isNewerRelease(previous, version)) return;
      this.remember(machineKey, version);
      if (!previous) return;

      const versionKey = `${STORAGE_PREFIX}.version.${version}`;
      if (this.read(versionKey)) return;
      this.remember(versionKey, "1");
      this.play();
    };

    // Paired machines and open tabs share one receipt for each release.
    const locks = navigator.locks;
    if (locks) void locks.request(STORAGE_PREFIX, record).catch(record);
    else record();
  }

  private read(key: string): string | undefined {
    try { return localStorage.getItem(key) ?? this.memory.get(key); }
    catch { return this.memory.get(key); }
  }

  private remember(key: string, value: string): void {
    this.memory.set(key, value);
    try { localStorage.setItem(key, value); } catch { /* Storage can be unavailable. */ }
  }

  play(): void {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const firework = document.createElement("div");
    firework.className = "release-firework";
    firework.dataset.testid = "release-firework";
    firework.setAttribute("aria-hidden", "true");
    const origin = document.createElement("div");
    origin.className = "release-firework-origin";
    const rocket = document.createElement("span");
    rocket.className = "release-firework-rocket";
    origin.append(rocket);

    for (let index = 0; index < SPARK_COUNT; index++) {
      const spark = document.createElement("span");
      spark.className = "release-firework-spark";
      spark.style.setProperty("--spark-turn", `${index * 360 / SPARK_COUNT}deg`);
      spark.style.setProperty("--spark-color", COLORS[index % COLORS.length]!);
      spark.style.setProperty("--spark-distance", String(SPREAD[index % SPREAD.length]));
      origin.append(spark);
    }

    firework.append(origin);
    document.body.append(firework);
    const effects = firework.getAnimations({ subtree: true });
    void Promise.allSettled(effects.map(effect => effect.finished)).then(() => firework.remove());
  }
}
