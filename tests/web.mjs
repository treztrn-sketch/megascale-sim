// Checks the web page's calculator against the Rust command line.
// Run after `cargo build --release`: node tests/web.mjs

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { duration, estimate } from "../docs/calc.js";

const binary = fileURLToPath(new URL("../target/release/megascale-sim", import.meta.url));
let checked = 0;
for (const pickaxe of ["wood", "stone", "iron", "diamond", "netherite"]) {
  for (const efficiency of [0, 1, 2, 3, 4, 5]) {
    for (const haste of [0, 1, 2]) {
      for (const [players, air] of [[1, 0], [1e6, 0.2], [8.3e9, 0]]) {
        const input = { players, pickaxe, efficiency, haste, air };
        const args = Object.entries(input).flatMap(([k, v]) => [`--${k}`, String(v)]);
        const out = execFileSync(binary, ["estimate", ...args], { encoding: "utf8" });
        const web = estimate(input);
        assert.equal(duration(web.seconds), out.match(/everywhere: (.*)/)[1], JSON.stringify(input));
        for (const l of web.layers) {
          const rate = Number(out.match(new RegExp(`${l.name}\\s+([\\d.]+)`))[1]);
          assert.ok(Math.abs(rate - l.blocksPerSecond) < 0.006, JSON.stringify(input));
        }
        checked++;
      }
    }
  }
}
console.log(`${checked} loadouts match the Rust estimator`);
