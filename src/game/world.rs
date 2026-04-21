use std::collections::HashMap;
use std::path::PathBuf;
use std::fs;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use bevy::prelude::*;
use super::blocks::BlockType;
use super::generation::Generator;
use super::chunks::Chunk;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldMetadata {
    pub name: String,
    pub seed: u32,
    pub created_at: i64,
    pub last_played: i64,
}

impl WorldMetadata {
    pub fn new(name: String, seed: u32) -> Self {
        let now = Utc::now().timestamp();
        Self {
            name,
            seed,
            created_at: now,
            last_played: now,
        }
    }

    pub fn to_display_string(&self) -> String {
        let created = DateTime::from_timestamp(self.created_at, 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        let played = DateTime::from_timestamp(self.last_played, 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        format!("Created: {}, Last: {}", created, played)
    }
}

#[derive(Component)]
pub struct VoxelWorld {
    pub metadata: WorldMetadata,
    pub chunks: HashMap<(i32, i32), Chunk>,
    pub generator: Generator,
    pub spawn_x: f32,
    pub spawn_z: f32,
    pub sea_level: i32,
}

impl VoxelWorld {
    pub fn new(name: String, seed: u32) -> Self {
        let generator = Generator::new(seed, 32);
        let spawn_x = ((seed as f32).sin() * 100.0).abs() % 200.0 - 100.0;
        let spawn_z = ((seed as f32).cos() * 100.0).abs() % 200.0 - 100.0;
        
        Self {
            metadata: WorldMetadata::new(name, seed),
            chunks: HashMap::new(),
            generator,
            spawn_x,
            spawn_z,
            sea_level: 32,
        }
    }

    pub fn get_chunk(&mut self, cx: i32, cz: i32) -> &Chunk {
        if !self.chunks.contains_key(&(cx, cz)) {
            let data = self.generator.generate_chunk(cx, cz);
            self.chunks.insert((cx, cz), Chunk::new(cx, cz, data));
        }
        self.chunks.get(&(cx, cz)).unwrap()
    }

    pub fn get_chunk_mut(&mut self, cx: i32, cz: i32) -> &mut Chunk {
        if !self.chunks.contains_key(&(cx, cz)) {
            let data = self.generator.generate_chunk(cx, cz);
            self.chunks.insert((cx, cz), Chunk::new(cx, cz, data));
        }
        self.chunks.get_mut(&(cx, cz)).unwrap()
    }

    pub fn get_block(&self, x: i32, y: i32, z: i32) -> BlockType {
        if y < 0 || y >= 16 {
            return BlockType::Air;
        }
        
        let cx = x.div_euclid(16);
        let cz = z.div_euclid(16);
        let lx = ((x % 16) + 16) % 16;
        let lz = ((z % 16) + 16) % 16;
        
        match self.chunks.get(&(cx, cz)) {
            Some(chunk) => chunk.get(lx as u8, y, lz as u8),
            None => BlockType::Air,
        }
    }

    pub fn find_ground_at(&self, x: i32, z: i32) -> i32 {
        let cx = x.div_euclid(16);
        let cz = z.div_euclid(16);
        let lx = ((x % 16) + 16) % 16;
        let lz = ((z % 16) + 16) % 16;
        
        match self.chunks.get(&(cx, cz)) {
            Some(chunk) => {
                for y in (0..16).rev() {
                    let block = chunk.get(lx as u8, y, lz as u8);
                    if block != BlockType::Air && block != BlockType::Water {
                        return y;
                    }
                }
                self.sea_level as i32
            }
            None => self.sea_level as i32,
        }
    }
}

#[derive(Component)]
pub struct WorldManager {
    pub worlds: HashMap<String, VoxelWorld>,
    pub current_world: Option<String>,
    pub worlds_dir: PathBuf,
}

impl WorldManager {
    pub fn new() -> Self {
        let worlds_dir = PathBuf::from("worlds");
        
        Self {
            worlds: HashMap::new(),
            current_world: None,
            worlds_dir,
        }
    }

    pub fn set_worlds_dir(&mut self, dir: PathBuf) {
        self.worlds_dir = dir.clone();
        if !self.worlds_dir.exists() {
            let _ = fs::create_dir_all(&self.worlds_dir);
        }
    }

    pub fn create_world(&mut self, name: String, seed: u32) -> &mut VoxelWorld {
        let world = VoxelWorld::new(name.clone(), seed);
        self.current_world = Some(name.clone());
        self.worlds.insert(name, world);
        self.worlds.get_mut(&name.clone()).unwrap()
    }

    pub fn get_current_world(&self) -> Option<&VoxelWorld> {
        self.current_world.as_ref().and_then(|name| self.worlds.get(name))
    }

    pub fn get_current_world_mut(&mut self) -> Option<&mut VoxelWorld> {
        if let Some(ref name) = self.current_world {
            self.worlds.get_mut(name)
        } else {
            None
        }
    }

    pub fn list_worlds(&self) -> Vec<String> {
        self.worlds.keys().cloned().collect()
    }
}

impl Default for WorldManager {
    fn default() -> Self {
        Self::new()
    }
}
