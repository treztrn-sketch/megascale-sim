//! Tick-by-tick simulation of every player.
//!
//! Each tick has two parallel phases separated by barriers:
//!
//! 1. Every thread advances its own players and publishes how many ran out of work.
//! 2. Every thread sums the counts of the threads before it, which gives it a
//!    private range of new columns to hand out in player order.
//!
//! Columns are therefore assigned in player order whatever the thread count, so
//! results depend only on the config, never on scheduling.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Barrier;
use std::thread;

use crate::mining::Loadout;
use crate::world::Column;

const IDLE: u64 = u64::MAX;

#[derive(Clone, Debug)]
pub struct Config {
    pub players: usize,
    pub columns: u64,
    pub column: Column,
    pub loadout: Loadout,
    pub seed: u64,
    pub threads: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Ticks until the last block broke.
    pub ticks: u64,
    pub blocks_mined: u64,
    /// Order-independent digest of how many blocks each player mined.
    pub fingerprint: u64,
}

#[derive(Clone)]
struct Player {
    column: u64,
    mined: u64,
    depth: u32,
    ticks_left: u32,
}

/// SplitMix64 finaliser.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

struct Region {
    /// Ticks to mine the block at each depth, top to bottom.
    cost: Vec<u32>,
    /// A block is air when its hash falls below this.
    air_below: u64,
    has_air: bool,
    seed: u64,
}

impl Region {
    fn new(cfg: &Config) -> Self {
        let cost = cfg
            .column
            .layers
            .iter()
            .flat_map(|l| {
                let ticks = cfg.loadout.ticks_per_block(l.hardness);
                std::iter::repeat_n(ticks, usize::from(l.thickness))
            })
            .collect();
        Region {
            cost,
            air_below: (cfg.column.air * u64::MAX as f64) as u64,
            has_air: cfg.column.air > 0.0,
            seed: mix(cfg.seed),
        }
    }

    /// First solid block at or below `depth`, or `None` at bedrock.
    fn next_solid(&self, column: u64, depth: u32) -> Option<u32> {
        let len = self.cost.len() as u32;
        if !self.has_air {
            return (depth < len).then_some(depth);
        }
        let column_hash = mix(self.seed ^ column);
        (depth..len).find(|&d| mix(column_hash ^ u64::from(d)) >= self.air_below)
    }
}

impl Player {
    /// Moves to the next solid block. Returns false when the column is finished.
    fn target(&mut self, region: &Region, depth: u32) -> bool {
        match region.next_solid(self.column, depth) {
            Some(d) => {
                self.depth = d;
                self.ticks_left = region.cost[d as usize];
                true
            }
            None => false,
        }
    }
}

/// Runs until every column is mined down to bedrock.
///
/// # Panics
/// If there are no players or no threads.
pub fn run(cfg: &Config) -> Outcome {
    assert!(cfg.players > 0 && cfg.threads > 0, "need at least one player and one thread");
    let region = Region::new(cfg);
    let mut players = vec![Player { column: IDLE, mined: 0, depth: 0, ticks_left: 0 }; cfg.players];
    let chunk = cfg.players.div_ceil(cfg.threads);
    let threads = cfg.players.div_ceil(chunk);
    let requests: Vec<AtomicU64> = (0..threads).map(|_| AtomicU64::new(0)).collect();
    let working: Vec<AtomicU64> = (0..threads).map(|_| AtomicU64::new(0)).collect();
    let barrier = Barrier::new(threads);

    let ticks = thread::scope(|s| {
        let handles: Vec<_> = players
            .chunks_mut(chunk)
            .enumerate()
            .map(|(id, mine)| {
                let (region, requests, working, barrier) = (&region, &requests, &working, &barrier);
                s.spawn(move || worker(id, mine, cfg.columns, region, requests, working, barrier))
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("worker panicked")).max().unwrap_or(0)
    });

    Outcome {
        ticks,
        blocks_mined: players.iter().map(|p| p.mined).sum(),
        fingerprint: players
            .iter()
            .enumerate()
            .fold(0, |acc, (i, p)| acc ^ mix(mix(i as u64) ^ p.mined)),
    }
}

fn worker(
    id: usize,
    players: &mut [Player],
    columns: u64,
    region: &Region,
    requests: &[AtomicU64],
    working: &[AtomicU64],
    barrier: &Barrier,
) -> u64 {
    let mut waiting: Vec<usize> = (0..players.len()).collect();
    let mut busy = 0u64;
    let mut next_column = 0u64;
    let mut tick = 0u64;
    loop {
        // Hand out columns until nobody is waiting. An all-air column needs another round.
        // Stop once nobody is waiting or mining.
        loop {
            requests[id].store(waiting.len() as u64, Relaxed);
            working[id].store(busy, Relaxed);
            barrier.wait();
            let before: u64 = requests[..id].iter().map(|r| r.load(Relaxed)).sum();
            let total: u64 = before + requests[id..].iter().map(|r| r.load(Relaxed)).sum::<u64>();
            let anyone_busy = working.iter().any(|w| w.load(Relaxed) > 0);
            barrier.wait();
            if total == 0 {
                if !anyone_busy {
                    return tick;
                }
                break;
            }
            let mut claim = next_column + before;
            waiting.retain(|&i| {
                let p = &mut players[i];
                let column = claim;
                claim += 1;
                if column >= columns {
                    p.column = IDLE;
                    return false;
                }
                p.column = column;
                let has_work = p.target(region, 0);
                busy += u64::from(has_work);
                !has_work
            });
            next_column += total;
        }

        tick += 1;
        for (i, p) in players.iter_mut().enumerate() {
            if p.column == IDLE {
                continue;
            }
            p.ticks_left -= 1;
            if p.ticks_left == 0 {
                p.mined += 1;
                let below = p.depth + 1;
                if !p.target(region, below) {
                    waiting.push(i);
                    busy -= 1;
                }
            }
        }
    }
}
