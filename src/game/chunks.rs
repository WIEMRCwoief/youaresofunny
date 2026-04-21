use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use super::blocks::BlockType;
use super::generation::ChunkData;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub x: i32,
    pub z: i32,
    pub voxels: Vec<BlockType>,
    pub dirty: bool,
}

impl Chunk {
    pub fn new(x: i32, z: i32, data: ChunkData) -> Self {
        Self {
            x,
            z,
            voxels: data.voxels,
            dirty: data.modified,
        }
    }

    pub fn get(&self, x: u8, y: i32, z: u8) -> BlockType {
        if y < 0 || y >= 16 {
            return BlockType::Air;
        }
        let idx = (y as usize * 16 * 16) + (z as usize * 16) + (x as usize);
        self.voxels.get(idx).copied().unwrap_or(BlockType::Air)
    }

    pub fn set(&mut self, x: u8, y: i32, z: u8, block: BlockType) {
        if y < 0 || y >= 16 {
            return;
        }
        let idx = (y as usize * 16 * 16) + (z as usize * 16) + (x as usize);
        if idx < self.voxels.len() {
            self.voxels[idx] = block;
            self.dirty = true;
        }
    }
}

pub const CHUNK_SIZE: i32 = 16;
