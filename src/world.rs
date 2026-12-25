//! A simplified Overworld: identical columns of stone over deepslate.

pub const STONE_HARDNESS: f64 = 1.5;
pub const DEEPSLATE_HARDNESS: f64 = 3.0;

/// Blocks along one side of the default world border (X/Z ±29,999,984).
pub const WORLD_SIDE: f64 = 59_999_968.0;

#[derive(Clone, Debug)]
pub struct Layer {
    pub name: &'static str,
    pub thickness: u16,
    pub hardness: f64,
}

#[derive(Clone, Debug)]
pub struct Column {
    /// Top to bottom.
    pub layers: Vec<Layer>,
    /// Share of blocks that are already air, 0.0 to 1.0. Stands in for caves.
    pub air: f64,
}

impl Column {
    /// Sea level down to the top of the bedrock layer.
    pub fn overworld(air: f64) -> Self {
        Column {
            layers: vec![
                Layer { name: "stone", thickness: 62, hardness: STONE_HARDNESS },
                Layer { name: "deepslate", thickness: 60, hardness: DEEPSLATE_HARDNESS },
            ],
            air,
        }
    }

    pub fn depth(&self) -> u32 {
        self.layers.iter().map(|l| u32::from(l.thickness)).sum()
    }
}

pub fn full_world_columns() -> f64 {
    WORLD_SIDE * WORLD_SIDE
}
