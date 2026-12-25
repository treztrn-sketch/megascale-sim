# megascale-sim

[![CI](https://github.com/treztrn-sketch/megascale-sim/actions/workflows/ci.yml/badge.svg)](https://github.com/treztrn-sketch/megascale-sim/actions/workflows/ci.yml)

**What happens when a million Minecraft players try to mine the entire world?**

A deterministic, multithreaded simulator in Rust with no dependencies. It runs
1,000,000 players tick by tick, at about 2 billion player-ticks per second on 4 threads.

**[Try it in your browser](https://treztrn-sketch.github.io/megascale-sim/)**: pick the players and gear, see the time.

## The answer

| Players | Gear | Time to reach bedrock everywhere |
|---|---|---|
| 1 million | Netherite, Efficiency V, Haste II | 3,091 years |
| 1 million | Netherite, Efficiency V, no beacon | 5,909 years |
| 1 million | Plain iron pickaxe | 12,138 years |
| 8.3 billion | Netherite, Efficiency V, Haste II | 136 days |

Deepslate is the problem. With the best gear, stone breaks instantly at 20 blocks per
second, but deepslate takes 2 ticks plus a 6-tick delay, or 2.5 blocks per second.
It is 49% of the blocks and 89% of the time.

## Try it

Needs [Rust](https://rustup.rs) 1.82 or newer.

```sh
cargo run --release -- estimate --players 8.3b
cargo run --release -- simulate --players 1m --columns 4m --air 0.2
cargo run --release -- help
```

## How it works

```mermaid
flowchart LR
    M[mining.rs<br>block-breaking rules] --> E[estimate.rs<br>closed form, full world]
    M --> S[sim.rs<br>every player, every tick]
    W[world.rs<br>stone over deepslate] --> E
    W --> S
    E <-->|tests compare| S
```

Each tick, every thread advances its own players and publishes how many need a new
column. A prefix sum over those counts gives each thread its own range of columns, so
work is always assigned in player order. The result is identical on 1 thread or 100.

| Threads | 1M players, 4M columns, 488M blocks | Player-ticks per second |
|---|---|---|
| 1 | 3.27 s | 662 million |
| 2 | 1.86 s | 1,168 million |
| 4 | 1.09 s | 1,981 million |

Single runs on a 4-core 2.1 GHz Intel Xeon cloud machine. Caves (`--air`) make it slower,
because every block needs a hash: about 840 million player-ticks per second at 20% air.

## Is it right?

The simulation and the closed form are separate code, and the tests compare them:

- Without caves, when columns divide evenly between players, they agree to the exact tick.
- With 20% caves and 100 columns per player, they agree within 2%. With fewer columns per
  player the gap grows, because everyone waits for the unluckiest player to finish.

The web page in `docs/` is a small JavaScript port of the closed form. `node tests/web.mjs`
checks 270 cases against the Rust command line.

Mining rules come from the [Minecraft Wiki](https://minecraft.wiki/w/Breaking) for Java Edition.

## What it leaves out

- Walking, falling, tool durability, lava and mobs. Players mine nonstop.
- Real terrain. Every column is 62 stone over 60 deepslate, from sea level to bedrock,
  with no oceans or mountains. Caves are random air blocks, not connected tunnels.
- Server limits. No real server could hold a million players.

## Next

- Mixed gear across the player base
- Walking time between columns
- Terrain and caves sampled from real seeds
