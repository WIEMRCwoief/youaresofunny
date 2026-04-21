use rand::Rng;
use super::blocks::BlockType;
use super::chunks::ChunkData;

pub struct ChunkData {
    pub voxels: Vec<BlockType>,
    pub modified: bool,
}

impl ChunkData {
    pub fn new() -> Self {
        Self {
            voxels: vec![BlockType::Air; 16 * 16 * 16],
            modified: false,
        }
    }

    pub fn get(&self, x: u8, y: i32, z: u8) -> BlockType {
        if y < 0 || y >= 16 { return BlockType::Air; }
        let idx = (y as usize * 16 * 16) + (z as usize * 16) + (x as usize);
        self.voxels.get(idx).copied().unwrap_or(BlockType::Air)
    }

    pub fn set(&mut self, x: u8, y: i32, z: u8, block: BlockType) {
        if y < 0 || y >= 16 { return; }
        let idx = (y as usize * 16 * 16) + (z as usize * 16) + (x as usize);
        if idx < self.voxels.len() {
            self.voxels[idx] = block;
            self.modified = true;
        }
    }
}

pub struct Generator {
    seed: u32,
    sea_level: i32,
}

impl Generator {
    pub fn new(seed: u32, sea_level: i32) -> Self {
        Self { seed, sea_level }
    }

    pub fn generate_chunk(&self, chunk_x: i32, chunk_z: i32) -> ChunkData {
        let mut chunk = ChunkData::new();
        let mut rng = rand::thread_rng();

        for lx in 0..16 {
            for lz in 0..16 {
                let height = 32 + (rng.gen::<f32>() * 20.0) as i32;
                
                for ly in 0..16 {
                    if ly == 0 {
                        chunk.set(lx as u8, 0, lz as u8, BlockType::Bedrock);
                    } else if ly < height - 3 {
                        let ore_roll = rng.gen::<f32>();
                        let block = if ore_roll > 0.92 {
                            BlockType::CoalOre
                        } else if ore_roll > 0.8 {
                            BlockType::Cobblestone
                        } else {
                            BlockType::Stone
                        };
                        chunk.set(lx as u8, ly, lz as u8, block);
                    } else if ly < height {
                        chunk.set(lx as u8, ly, lz as u8, BlockType::Dirt);
                    } else if ly == height {
                        chunk.set(lx as u8, ly, lz as u8, BlockType::Grass);
                    } else if ly < self.sea_level {
                        chunk.set(lx as u8, ly, lz as u8, BlockType::Water);
                    }
                }

                if height > self.sea_level && rng.gen::<f32>() > 0.95 {
                    self.spawn_tree(&mut chunk, lx as u8, height, lz as u8);
                }
            }
        }
        chunk
    }

    fn spawn_tree(&self, chunk: &mut ChunkData, x: u8, y: i32, z: u8) {
        if y + 4 >= 16 { return; }
        chunk.set(x, y, z, BlockType::OakWood);
        if y + 1 < 16 { chunk.set(x, y + 1, z, BlockType::OakWood); }
        if y + 2 < 16 { chunk.set(x, y + 2, z, BlockType::OakWood); }
        
        let leaf_y = if y + 3 < 16 { y + 3 } else { y + 2 };
        
        for lx in 0..=2u8 {
            for lz in 0..=2u8 {
                let check_x = (x as i32 + lx as i32 - 1) as u8;
                let check_z = (z as i32 + lz as i32 - 1) as u8;
                if check_x < 16 && check_z < 16 && leaf_y < 16 && (lx != 1 || lz != 1) {
                    let current = chunk.get(check_x, leaf_y, check_z);
                    if current == BlockType::Air {
                        chunk.set(check_x, leaf_y, check_z, BlockType::OakLeaves);
                    }
                }
            }
        }
    }
}

pub fn generate_random_seed() -> u32 {
    rand::thread_rng().gen()
}

pub fn generate_chunk_data(chunk_x: i32, chunk_z: i32, seed: u32) -> ChunkData {
    let generator = Generator::new(seed, 32);
    generator.generate_chunk(chunk_x, chunk_z)
}
