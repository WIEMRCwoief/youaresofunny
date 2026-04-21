use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Component)]
pub enum BlockType {
    Air,
    Grass,
    Dirt,
    Stone,
    Sand,
    Water,
    OakWood,
    OakLeaves,
    Cobblestone,
    CoalOre,
    Bedrock,
}

impl BlockType {
    pub fn get_color(&self) -> Color {
        match self {
            BlockType::Air => Color::NONE,
            BlockType::Grass => Color::rgb(0.30, 0.60, 0.16),
            BlockType::Dirt => Color::rgb(0.55, 0.27, 0.07),
            BlockType::Stone => Color::rgb(0.50, 0.50, 0.50),
            BlockType::Sand => Color::rgb(0.96, 0.64, 0.38),
            BlockType::Water => Color::rgba(0.12, 0.56, 1.0, 0.6),
            BlockType::OakWood => Color::rgb(0.40, 0.26, 0.13),
            BlockType::OakLeaves => Color::rgb(0.13, 0.55, 0.13),
            BlockType::Cobblestone => Color::rgb(0.45, 0.45, 0.45),
            BlockType::CoalOre => Color::rgb(0.25, 0.25, 0.25),
            BlockType::Bedrock => Color::rgb(0.1, 0.1, 0.1),
        }
    }

    pub fn is_solid(&self) -> bool {
        !matches!(self, BlockType::Air | BlockType::Water)
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            BlockType::Air => "Air",
            BlockType::Grass => "Grass",
            BlockType::Dirt => "Dirt",
            BlockType::Stone => "Stone",
            BlockType::Sand => "Sand",
            BlockType::Water => "Water",
            BlockType::OakWood => "Oak Wood",
            BlockType::OakLeaves => "Oak Leaves",
            BlockType::Cobblestone => "Cobblestone",
            BlockType::CoalOre => "Coal Ore",
            BlockType::Bedrock => "Bedrock",
        }
    }
}

impl Default for BlockType {
    fn default() -> Self {
        BlockType::Air
    }
}
