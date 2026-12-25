//! Closed-form totals. Assumes players never stop, walk or get in each other's way.

use crate::mining::{Loadout, TICKS_PER_SECOND};
use crate::world::Column;

pub const SECONDS_PER_YEAR: f64 = 365.25 * 86_400.0;

#[derive(Debug)]
pub struct LayerCost {
    pub name: &'static str,
    pub blocks: f64,
    pub blocks_per_second: f64,
    /// Player-ticks spent in this layer across the whole region.
    pub ticks: f64,
}

#[derive(Debug)]
pub struct Estimate {
    pub layers: Vec<LayerCost>,
    pub players: f64,
}

impl Estimate {
    pub fn new(column: &Column, columns: f64, loadout: &Loadout, players: f64) -> Self {
        let layers = column
            .layers
            .iter()
            .map(|layer| {
                let blocks = columns * f64::from(layer.thickness) * (1.0 - column.air);
                let per_block = f64::from(loadout.ticks_per_block(layer.hardness));
                LayerCost {
                    name: layer.name,
                    blocks,
                    blocks_per_second: TICKS_PER_SECOND / per_block,
                    ticks: blocks * per_block,
                }
            })
            .collect();
        Estimate { layers, players }
    }

    pub fn blocks(&self) -> f64 {
        self.layers.iter().map(|l| l.blocks).sum()
    }

    pub fn player_ticks(&self) -> f64 {
        self.layers.iter().map(|l| l.ticks).sum()
    }

    pub fn wall_ticks(&self) -> f64 {
        self.player_ticks() / self.players
    }

    pub fn wall_seconds(&self) -> f64 {
        self.wall_ticks() / TICKS_PER_SECOND
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::full_world_columns;

    #[test]
    fn a_million_players_need_about_three_thousand_years() {
        let e = Estimate::new(&Column::overworld(0.0), full_world_columns(), &Loadout::MAX, 1e6);
        let years = e.wall_seconds() / SECONDS_PER_YEAR;
        assert!((3_080.0..3_100.0).contains(&years), "{years}");
        let deepslate_share = e.layers[1].ticks / e.player_ticks();
        assert!((0.88..0.89).contains(&deepslate_share), "{deepslate_share}");
    }
}
