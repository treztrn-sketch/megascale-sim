// Browser port of src/mining.rs, src/world.rs and src/estimate.rs.
// tests/web.mjs checks it against the Rust command line.

const TICKS_PER_SECOND = 20;
const BREAK_DELAY_TICKS = 6;
const SECONDS_PER_YEAR = 365.25 * 86400;
const WORLD_SIDE = 59_999_968;
const PICKAXE_SPEED = { wood: 2, stone: 4, iron: 6, diamond: 8, netherite: 9 };
const LAYERS = [
  { name: "stone", thickness: 62, hardness: 1.5 },
  { name: "deepslate", thickness: 60, hardness: 3 },
];

function ticksPerBlock({ pickaxe, efficiency, haste }, hardness) {
  const enchant = efficiency === 0 ? 0 : efficiency ** 2 + 1;
  const speed = (PICKAXE_SPEED[pickaxe] + enchant) * (1 + 0.2 * haste);
  const progress = speed / hardness / 30;
  return progress >= 1 ? 1 : Math.ceil(1 / progress) + BREAK_DELAY_TICKS;
}

export function estimate({ players, air, ...loadout }) {
  const layers = LAYERS.map(({ name, thickness, hardness }) => {
    const perBlock = ticksPerBlock(loadout, hardness);
    const blocks = WORLD_SIDE ** 2 * thickness * (1 - air);
    return { name, blocks, blocksPerSecond: TICKS_PER_SECOND / perBlock, ticks: blocks * perBlock };
  });
  const blocks = layers.reduce((sum, l) => sum + l.blocks, 0);
  const ticks = layers.reduce((sum, l) => sum + l.ticks, 0);
  for (const l of layers) {
    l.blockShare = l.blocks / blocks;
    l.timeShare = l.ticks / ticks;
  }
  const seconds = ticks / players / TICKS_PER_SECOND;
  return { layers, blocks, seconds, years: seconds / SECONDS_PER_YEAR };
}

export function duration(seconds) {
  const years = seconds / SECONDS_PER_YEAR;
  if (years >= 1) return `${Math.round(years).toLocaleString("en-US")} years`;
  if (seconds >= 86400) return `${(seconds / 86400).toFixed(1)} days`;
  return `${seconds.toFixed(1)} seconds`;
}
