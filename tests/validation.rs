//! The simulation and the closed form are written independently, so they check each other.

use megascale_sim::estimate::Estimate;
use megascale_sim::mining::Loadout;
use megascale_sim::sim::{run, Config};
use megascale_sim::world::Column;

fn config(players: usize, columns: u64, air: f64, threads: usize) -> Config {
    Config {
        players,
        columns,
        column: Column::overworld(air),
        loadout: Loadout::MAX,
        seed: 7,
        threads,
    }
}

fn estimate(cfg: &Config) -> Estimate {
    Estimate::new(&cfg.column, cfg.columns as f64, &cfg.loadout, cfg.players as f64)
}

#[test]
fn matches_closed_form_exactly_when_work_divides_evenly() {
    let cfg = config(1_000, 3_000, 0.0, 4);
    let (out, est) = (run(&cfg), estimate(&cfg));
    assert_eq!(out.ticks as f64, est.wall_ticks());
    assert_eq!(out.blocks_mined as f64, est.blocks());
}

#[test]
fn stays_close_to_closed_form_with_caves() {
    let cfg = config(1_000, 100_000, 0.2, 4);
    let (out, est) = (run(&cfg), estimate(&cfg));
    let time_error = (out.ticks as f64 / est.wall_ticks() - 1.0).abs();
    let block_error = (out.blocks_mined as f64 / est.blocks() - 1.0).abs();
    assert!(time_error < 0.02, "time off by {time_error}");
    assert!(block_error < 0.005, "blocks off by {block_error}");
}

#[test]
fn thread_count_never_changes_the_result() {
    let baseline = run(&config(997, 10_007, 0.3, 1));
    for threads in [2, 3, 8] {
        assert_eq!(run(&config(997, 10_007, 0.3, threads)), baseline, "{threads} threads");
    }
}

#[test]
fn handles_degenerate_inputs() {
    assert_eq!(run(&config(10, 0, 0.0, 4)).ticks, 0);
    assert_eq!(run(&config(10, 50, 1.0, 4)).blocks_mined, 0);
    let more_players_than_work = run(&config(100, 3, 0.0, 8));
    assert_eq!(more_players_than_work.blocks_mined, 3 * 122);
}
