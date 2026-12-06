#!/usr/bin/env node
// `npm run build -- <vite args>` ends here. Both Vite builds (the app, then the
// theme specimen beside it) must get those arguments: as two npm commands in
// one script, journey_dist.py's `--outDir` would reach only the last one and
// the app build would write into the tracked dist.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const vite = fileURLToPath(new URL("../node_modules/.bin/vite", import.meta.url));

for (const config of [[], ["--config", "vite.specimen.config.ts"]]) {
  const build = spawnSync(vite, ["build", ...config, ...process.argv.slice(2)], { cwd: root, stdio: "inherit" });
  if (build.status !== 0) process.exit(build.status ?? 1);
}
