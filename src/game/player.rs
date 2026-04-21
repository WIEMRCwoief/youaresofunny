use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use super::blocks::BlockType;

pub const HOTBAR_SIZE: usize = 9;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub hotbar: [BlockType; HOTBAR_SIZE],
    pub selected_slot: usize,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            hotbar: [
                BlockType::Grass,
                BlockType::Dirt,
                BlockType::Stone,
                BlockType::Sand,
                BlockType::OakWood,
                BlockType::OakLeaves,
                BlockType::Cobblestone,
                BlockType::CoalOre,
                BlockType::Air,
            ],
            selected_slot: 0,
        }
    }
}

impl Inventory {
    pub fn get_selected_block(&self) -> BlockType {
        self.hotbar[self.selected_slot]
    }

    pub fn select_slot(&mut self, slot: usize) {
        if slot < HOTBAR_SIZE {
            self.selected_slot = slot;
        }
    }
}

#[derive(Debug, Clone, Copy, Component)]
pub struct PlayerPhysics {
    pub velocity: Vec3,
    pub on_ground: bool,
    pub is_flying: bool,
}

impl Default for PlayerPhysics {
    fn default() -> Self {
        Self { velocity: Vec3::ZERO, on_ground: false, is_flying: false }
    }
}

#[derive(Debug, Clone, Copy, Component)]
pub struct FirstPersonCamera {
    pub pitch: f32,
    pub yaw: f32,
    pub sensitivity: f32,
}

impl Default for FirstPersonCamera {
    fn default() -> Self {
        Self { pitch: 0.0, yaw: 0.0, sensitivity: 0.002 }
    }
}

impl FirstPersonCamera {
    pub fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.cos() * self.pitch.cos(), self.pitch.sin(), self.yaw.sin() * self.pitch.cos()).normalize()
    }
    pub fn right(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin()).normalize()
    }
}

#[derive(Debug, Clone, Copy, Component)]
pub struct BlockBreak {
    pub target_voxel: Option<(i32, i32, i32)>,
    pub break_progress: f32,
    pub breaking: bool,
}

impl Default for BlockBreak {
    fn default() -> Self {
        Self { target_voxel: None, break_progress: 0.0, breaking: false }
    }
}
