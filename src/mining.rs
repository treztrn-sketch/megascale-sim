//! Block-breaking rules for Minecraft: Java Edition.
//!
//! Source: <https://minecraft.wiki/w/Breaking>

pub const TICKS_PER_SECOND: f64 = 20.0;

/// Ticks lost between two blocks, unless the block breaks instantly.
pub const BREAK_DELAY_TICKS: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pickaxe {
    Wood,
    Stone,
    Iron,
    Diamond,
    Netherite,
}

impl Pickaxe {
    fn base_speed(self) -> f64 {
        match self {
            Pickaxe::Wood => 2.0,
            Pickaxe::Stone => 4.0,
            Pickaxe::Iron => 6.0,
            Pickaxe::Diamond => 8.0,
            Pickaxe::Netherite => 9.0,
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "wood" => Pickaxe::Wood,
            "stone" => Pickaxe::Stone,
            "iron" => Pickaxe::Iron,
            "diamond" => Pickaxe::Diamond,
            "netherite" => Pickaxe::Netherite,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Loadout {
    pub pickaxe: Pickaxe,
    pub efficiency: u32,
    pub haste: u32,
}

impl Loadout {
    /// Best survival gear: netherite, Efficiency V, Haste II beacon.
    pub const MAX: Loadout = Loadout {
        pickaxe: Pickaxe::Netherite,
        efficiency: 5,
        haste: 2,
    };

    pub fn speed(&self) -> f64 {
        let enchant = match self.efficiency {
            0 => 0.0,
            level => f64::from(level * level + 1),
        };
        (self.pickaxe.base_speed() + enchant) * (1.0 + 0.2 * f64::from(self.haste))
    }

    /// Ticks from starting one block to starting the next.
    ///
    /// Assumes the pickaxe can harvest the block, which holds for stone and deepslate.
    pub fn ticks_per_block(&self, hardness: f64) -> u32 {
        let progress_per_tick = self.speed() / hardness / 30.0;
        if progress_per_tick >= 1.0 {
            1
        } else {
            (1.0 / progress_per_tick).ceil() as u32 + BREAK_DELAY_TICKS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{DEEPSLATE_HARDNESS, STONE_HARDNESS};

    #[test]
    fn diamond_max_speed_matches_wiki_example() {
        let diamond = Loadout { pickaxe: Pickaxe::Diamond, ..Loadout::MAX };
        assert!((diamond.speed() - 47.6).abs() < 1e-9);
    }

    #[test]
    fn max_gear_insta_mines_stone_but_not_deepslate() {
        assert_eq!(Loadout::MAX.ticks_per_block(STONE_HARDNESS), 1);
        assert_eq!(Loadout::MAX.ticks_per_block(DEEPSLATE_HARDNESS), 2 + BREAK_DELAY_TICKS);
    }

    #[test]
    fn losing_the_beacon_loses_insta_mining() {
        let no_haste = Loadout { haste: 0, ..Loadout::MAX };
        assert_eq!(no_haste.ticks_per_block(STONE_HARDNESS), 2 + BREAK_DELAY_TICKS);
    }
}
