use std::collections::HashMap;
use std::process::ExitCode;
use std::time::Instant;

use megascale_sim::estimate::{Estimate, SECONDS_PER_YEAR};
use megascale_sim::mining::{Loadout, Pickaxe};
use megascale_sim::sim::{run, Config};
use megascale_sim::world::{full_world_columns, Column};

const USAGE: &str = "\
Usage: megascale-sim <command> [options]

Commands:
  estimate   How long to mine the whole Overworld, sea level to bedrock
  simulate   Run every player tick by tick on a smaller region

Options:
  --players N       Accepts k, m and b suffixes, e.g. 8.3b   [default: 1m]
  --pickaxe NAME    wood, stone, iron, diamond, netherite    [default: netherite]
  --efficiency N    0 to 5                                   [default: 5]
  --haste N         0 to 2                                   [default: 2]
  --air F           Share of blocks that are caves, 0 to 1   [default: 0]

Simulate only:
  --columns N       Size of the region                       [default: 4m]
  --seed N          Cave layout                              [default: 0]
  --threads N                                                [default: all cores]
";

struct Options(HashMap<String, String>);

impl Options {
    fn parse(args: &[String], allowed: &[&str]) -> Result<Self, String> {
        let mut map = HashMap::new();
        let mut it = args.iter();
        while let Some(flag) = it.next() {
            let name = flag
                .strip_prefix("--")
                .filter(|n| allowed.contains(n))
                .ok_or_else(|| format!("unknown option '{flag}'"))?;
            let value = it.next().ok_or_else(|| format!("{flag} needs a value"))?;
            map.insert(name.to_string(), value.clone());
        }
        Ok(Options(map))
    }

    fn number(&self, name: &str, default: f64, min: f64, max: f64) -> Result<f64, String> {
        let Some(text) = self.0.get(name) else { return Ok(default) };
        let lower = text.to_lowercase();
        let (digits, scale) = match lower.as_bytes().last() {
            Some(b'k') => (&lower[..lower.len() - 1], 1e3),
            Some(b'm') => (&lower[..lower.len() - 1], 1e6),
            Some(b'b') => (&lower[..lower.len() - 1], 1e9),
            _ => (lower.as_str(), 1.0),
        };
        let value = digits
            .parse::<f64>()
            .map_err(|_| format!("--{name}: '{text}' is not a number"))?
            * scale;
        if (min..=max).contains(&value) {
            Ok(value)
        } else {
            Err(format!("--{name} must be between {min} and {max}"))
        }
    }

    fn whole(&self, name: &str, default: f64, min: f64, max: f64) -> Result<u64, String> {
        let value = self.number(name, default, min, max)?.round();
        Ok(value as u64)
    }

    fn loadout(&self) -> Result<Loadout, String> {
        let pickaxe = match self.0.get("pickaxe") {
            None => Pickaxe::Netherite,
            Some(name) => {
                Pickaxe::parse(name).ok_or_else(|| format!("unknown pickaxe '{name}'"))?
            }
        };
        Ok(Loadout {
            pickaxe,
            efficiency: self.whole("efficiency", 5.0, 0.0, 5.0)? as u32,
            haste: self.whole("haste", 2.0, 0.0, 2.0)? as u32,
        })
    }

    fn column(&self) -> Result<Column, String> {
        Ok(Column::overworld(self.number("air", 0.0, 0.0, 1.0)?))
    }
}

fn duration(seconds: f64) -> String {
    let days = seconds / 86_400.0;
    if seconds >= SECONDS_PER_YEAR {
        format!("{} years", commas(seconds / SECONDS_PER_YEAR))
    } else if days >= 1.0 {
        format!("{days:.1} days")
    } else {
        format!("{seconds:.1} seconds")
    }
}

fn commas(value: f64) -> String {
    let digits = format!("{value:.0}");
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn estimate(args: &[String]) -> Result<(), String> {
    let opts = Options::parse(args, &["players", "pickaxe", "efficiency", "haste", "air"])?;
    let players = opts.whole("players", 1e6, 1.0, 1e15)? as f64;
    let est = Estimate::new(&opts.column()?, full_world_columns(), &opts.loadout()?, players);

    println!("{} players, {:.3e} blocks\n", commas(players), est.blocks());
    println!("{:<12}{:>12}{:>14}{:>12}", "layer", "blocks/sec", "of all blocks", "of all time");
    for l in &est.layers {
        // Zero blocks leaves no shares to report.
        let share = |part: f64, whole: f64| if whole > 0.0 { 100.0 * part / whole } else { 0.0 };
        println!(
            "{:<12}{:>12.2}{:>13.1}%{:>11.1}%",
            l.name,
            l.blocks_per_second,
            share(l.blocks, est.blocks()),
            share(l.ticks, est.player_ticks()),
        );
    }
    println!("\nTime to reach bedrock everywhere: {}", duration(est.wall_seconds()));
    Ok(())
}

fn simulate(args: &[String]) -> Result<(), String> {
    let opts = Options::parse(
        args,
        &["players", "pickaxe", "efficiency", "haste", "air", "columns", "seed", "threads"],
    )?;
    let cores = std::thread::available_parallelism().map_or(1, usize::from) as f64;
    let cfg = Config {
        players: opts.whole("players", 1e6, 1.0, 1e8)? as usize,
        columns: opts.whole("columns", 4e6, 1.0, 1e12)?,
        column: opts.column()?,
        loadout: opts.loadout()?,
        seed: opts.whole("seed", 0.0, 0.0, 9e15)?,
        threads: opts.whole("threads", cores, 1.0, 1024.0)? as usize,
    };
    let est = Estimate::new(&cfg.column, cfg.columns as f64, &cfg.loadout, cfg.players as f64);

    let start = Instant::now();
    let out = run(&cfg);
    let elapsed = start.elapsed().as_secs_f64();

    println!("players        {}", commas(cfg.players as f64));
    println!("columns        {}", commas(cfg.columns as f64));
    println!("blocks mined   {}", commas(out.blocks_mined as f64));
    println!("game time      {} ticks ({})", out.ticks, duration(out.ticks as f64 / 20.0));
    println!("closed form    {:.1} ticks", est.wall_ticks());
    println!("fingerprint    {:016x}", out.fingerprint);
    println!(
        "speed          {:.2}s on {} threads, {:.0}M player-ticks/sec",
        elapsed,
        cfg.threads,
        out.ticks as f64 * cfg.players as f64 / elapsed / 1e6
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((cmd, rest)) if cmd == "estimate" => estimate(rest),
        Some((cmd, rest)) if cmd == "simulate" => simulate(rest),
        Some((cmd, _)) if cmd == "help" || cmd == "--help" || cmd == "-h" => {
            print!("{USAGE}");
            Ok(())
        }
        Some((cmd, _)) => Err(format!("unknown command '{cmd}'\n\n{USAGE}")),
        None => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
