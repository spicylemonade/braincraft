#![allow(dead_code)]

pub const WIDTH: usize = 16;
pub const HEIGHT: usize = 16;
pub const DEPTH: usize = 16;
pub const WORLD_SIZE: usize = WIDTH * HEIGHT * DEPTH;
pub const WORLD_CHUNKS_X: usize = 8;
pub const WORLD_CHUNKS_Y: usize = 8;
pub const WORLD_BLOCK_WIDTH: usize = WORLD_CHUNKS_X * WIDTH;
pub const WORLD_BLOCK_HEIGHT: usize = WORLD_CHUNKS_Y * HEIGHT;
pub const SPAWN_CHUNK_X: usize = WORLD_CHUNKS_X / 2;
pub const SPAWN_CHUNK_Y: usize = WORLD_CHUNKS_Y / 2;

pub const AIR: u8 = 0;
pub const GRASS: u8 = 1;
pub const DIRT: u8 = 2;
pub const STONE: u8 = 3;
pub const SAND: u8 = 4;
pub const GRAVEL: u8 = 5;
pub const LOG: u8 = 6;
pub const LEAVES: u8 = 7;

pub const BLOCK_COUNT: usize = 8;
pub const SOLID_BLOCKS: [u8; 7] = [GRASS, DIRT, STONE, SAND, GRAVEL, LOG, LEAVES];
pub const PLACEABLE_BLOCKS: [u8; 7] = SOLID_BLOCKS;

pub const BLOCK_NAMES: [&str; BLOCK_COUNT] = [
    "Air", "Grass", "Dirt", "Stone", "Sand", "Gravel", "Log", "Leaves",
];
pub const BLOCK_GLYPHS: [char; BLOCK_COUNT] = ['.', 'G', 'D', 'S', 'A', 'V', 'L', '*'];
pub const BLOCK_COLORS: [(u8, u8, u8); BLOCK_COUNT] = [
    (0, 0, 0),
    (106, 168, 79),
    (121, 85, 58),
    (124, 131, 138),
    (194, 178, 128),
    (136, 126, 118),
    (102, 81, 49),
    (76, 134, 64),
];

pub const MATERIAL_GRASS_TOP: u8 = 0;
pub const MATERIAL_GRASS_SIDE: u8 = 1;
pub const MATERIAL_DIRT: u8 = 2;
pub const MATERIAL_STONE: u8 = 3;
pub const MATERIAL_SAND: u8 = 4;
pub const MATERIAL_GRAVEL: u8 = 5;
pub const MATERIAL_LOG_SIDE: u8 = 6;
pub const MATERIAL_LOG_TOP: u8 = 7;
pub const MATERIAL_LEAVES: u8 = 8;
pub const MATERIAL_COUNT: usize = 9;

pub const MATERIAL_NAMES: [&str; MATERIAL_COUNT] = [
    "grass_top",
    "grass_side",
    "dirt",
    "stone",
    "sand",
    "gravel",
    "log_side",
    "log_top",
    "leaves",
];

pub const TEXTURE_PACK_DIR: &str =
    "InventivetalentDev minecraft-assets 1.19.3 assets-minecraft_textures_block";
pub const TEXTURE_FILENAMES: [&str; MATERIAL_COUNT] = [
    "grass_block_top.png",
    "grass_block_side.png",
    "dirt.png",
    "stone.png",
    "sand.png",
    "gravel.png",
    "oak_log.png",
    "oak_log_top.png",
    "oak_leaves.png",
];

pub const FACE_TOP: usize = 0;
pub const FACE_SIDE: usize = 1;
pub const FACE_BOTTOM: usize = 2;
pub const FACE_COUNT: usize = 3;

pub const ACTION_NONE: u8 = 0;
pub const ACTION_BREAK: u8 = 1;
pub const ACTION_PLACE: u8 = 2;
pub const ACTION_SELECT: u8 = 3;
pub const ACTION_QUIT: u8 = 4;
pub const ACTION_LOAD_CHUNK: u8 = 5;
pub const ACTION_ATTACK: u8 = 6;

pub const RESULT_NONE: u8 = 0;
pub const RESULT_BREAK: u8 = 1;
pub const RESULT_PLACE: u8 = 2;
pub const RESULT_SELECT: u8 = 3;
pub const RESULT_QUIT: u8 = 4;
pub const RESULT_LOAD_CHUNK: u8 = 5;
pub const RESULT_ATTACK: u8 = 6;
pub const RESULT_ATTACK_KILL: u8 = 7;

pub const RUNNING: usize = 0;
pub const ACTION: usize = 1;
pub const ACTION_X: usize = 2;
pub const ACTION_Y: usize = 3;
pub const ACTION_Z: usize = 4;
pub const SELECTED: usize = 5;
pub const INVENTORY_START: usize = 6;
pub const INVENTORY_END: usize = INVENTORY_START + BLOCK_COUNT - 1;
pub const DIRTY: usize = 14;
pub const TICK_DONE: usize = 15;
pub const REQUEST_BLOCK: usize = 16;
pub const LAST_RESULT: usize = 17;
pub const PLAYER_X: usize = 18;
pub const PLAYER_Y: usize = 19;
pub const PLAYER_Z: usize = 20;
pub const CURRENT_CHUNK_X: usize = 21;
pub const CURRENT_CHUNK_Y: usize = 22;
pub const REQUEST_CHUNK_X: usize = 23;
pub const REQUEST_CHUNK_Y: usize = 24;
pub const RENDER_MODE: usize = 25;
pub const RENDER_REQUEST: usize = 26;
pub const DAY_PHASE: usize = 27;
pub const DAY_TICK: usize = 28;
pub const AMBIENT_LEVEL: usize = 29;
pub const DAY_SUBTICK: usize = 30;
pub const INPUT_FORWARD: usize = 31;
pub const INPUT_BACK: usize = 32;
pub const INPUT_LEFT: usize = 33;
pub const INPUT_RIGHT: usize = 34;
pub const INPUT_JUMP: usize = 35;
pub const INPUT_SPRINT: usize = 36;
pub const INPUT_ATTACK: usize = 37;
pub const VIEW_DIR: usize = 38;
pub const PLAYER_GROUNDED: usize = 39;
pub const PLAYER_JUMP_LOCK: usize = 40;
pub const PLAYER_MOVE_TIMER: usize = 41;
pub const MOVE_INTENT: usize = 42;
pub const PLAYER_JUMP_REMAINING: usize = 43;
pub const PLAYER_VERTICAL_TIMER: usize = 44;
pub const PENDING_DROP_ACTIVE: usize = 45;
pub const PENDING_DROP_BLOCK: usize = 46;
pub const PENDING_DROP_X: usize = 47;
pub const PENDING_DROP_Y: usize = 48;
pub const PENDING_DROP_Z: usize = 49;
pub const CURRENT_CHUNK_X_HI: usize = 50;
pub const CURRENT_CHUNK_Y_HI: usize = 51;
pub const REQUEST_CHUNK_X_HI: usize = 52;
pub const REQUEST_CHUNK_Y_HI: usize = 53;

pub const RENDER_MODE_RUST: u8 = 0;
pub const RENDER_MODE_BRAINFUCK: u8 = 1;

pub const DAY_PHASE_DAY: u8 = 0;
pub const DAY_PHASE_DUSK: u8 = 1;
pub const DAY_PHASE_NIGHT: u8 = 2;
pub const DAY_PHASE_DAWN: u8 = 3;

pub const DAY_SKY_COLORS: [(u8, u8, u8); 4] = [
    (113, 186, 255),
    (255, 166, 99),
    (24, 32, 74),
    (255, 197, 140),
];

pub const DAY_LIGHT_FACTORS: [u8; 4] = [100, 72, 38, 86];

pub const DAY_SUBTICK_DIVISOR: u8 = 20;
pub const DAY_LENGTH_TICKS: u8 = 120;
pub const DAY_TRANSITION_TICKS: u8 = 40;
pub const DAY_TRANSITION_HALF_TICKS: u8 = DAY_TRANSITION_TICKS / 2;

pub const AMBIENT_LEVEL_DAY: u8 = 3;
pub const AMBIENT_LEVEL_DIM: u8 = 2;
pub const AMBIENT_LEVEL_DARK: u8 = 1;
pub const AMBIENT_LEVEL_NIGHT: u8 = 0;

pub const MOVE_INTENT_NONE: u8 = 0;
pub const MOVE_INTENT_EAST: u8 = 1;
pub const MOVE_INTENT_SOUTH: u8 = 2;
pub const MOVE_INTENT_WEST: u8 = 3;
pub const MOVE_INTENT_NORTH: u8 = 4;

pub const DROP_START: usize = 54;
pub const DROP_SLOT_COUNT: usize = 8;
pub const DROP_SLOT_SIZE: usize = 6;
pub const DROP_ACTIVE_OFFSET: usize = 0;
pub const DROP_BLOCK_OFFSET: usize = 1;
pub const DROP_X_OFFSET: usize = 2;
pub const DROP_Y_OFFSET: usize = 3;
pub const DROP_Z_OFFSET: usize = 4;
pub const DROP_AGE_OFFSET: usize = 5;
pub const MAX_DROP_AGE: u8 = 180;

pub const MATERIAL_TABLE_START: usize = DROP_START + DROP_SLOT_COUNT * DROP_SLOT_SIZE;
pub const MATERIAL_TABLE_SIZE: usize = BLOCK_COUNT * FACE_COUNT;
pub const MOB_START: usize = MATERIAL_TABLE_START + MATERIAL_TABLE_SIZE;
pub const MOB_SLOT_COUNT: usize = 2;
pub const MOB_SLOT_SIZE: usize = 9;
pub const MOB_ACTIVE_OFFSET: usize = 0;
pub const MOB_KIND_OFFSET: usize = 1;
pub const MOB_X_OFFSET: usize = 2;
pub const MOB_Y_OFFSET: usize = 3;
pub const MOB_Z_OFFSET: usize = 4;
pub const MOB_DIR_OFFSET: usize = 5;
pub const MOB_TIMER_OFFSET: usize = 6;
pub const MOB_GAIT_OFFSET: usize = 7;
pub const MOB_HP_OFFSET: usize = 8;

pub const MOB_KIND_SHEEP: u8 = 0;
pub const MOB_KIND_COW: u8 = 1;
pub const MOB_KIND_COUNT: usize = 2;
pub const MOB_NAMES: [&str; MOB_KIND_COUNT] = ["Sheep", "Cow"];
pub const MOB_COLORS: [(u8, u8, u8); MOB_KIND_COUNT] = [(236, 232, 228), (141, 92, 60)];

pub const MOB_DIR_EAST: u8 = 0;
pub const MOB_DIR_SOUTH: u8 = 1;
pub const MOB_DIR_WEST: u8 = 2;
pub const MOB_DIR_NORTH: u8 = 3;
pub const MOB_MOVE_INTERVAL: u8 = 18;
pub const MOB_GAIT_STEPS: u8 = 4;
pub const PLAYER_ATTACK_RANGE: u8 = 2;
pub const PLAYER_JUMP_HEIGHT: u8 = 4;
pub const PLAYER_JUMP_INTERVAL: u8 = 2;
pub const PLAYER_FALL_INTERVAL: u8 = 2;
pub const PLAYER_MOVE_INTERVAL: u8 = 6;
pub const PLAYER_SPRINT_INTERVAL: u8 = 3;
pub const MOB_INITIAL_HP: [u8; MOB_KIND_COUNT] = [2, 3];
pub const MOB_DROP_BLOCK: [u8; MOB_KIND_COUNT] = [LEAVES, LOG];

pub const MOB_PALETTE_BODY: usize = 0;
pub const MOB_PALETTE_HEAD: usize = 1;
pub const MOB_PALETTE_ACCENT: usize = 2;
pub const MOB_PALETTE_DETAIL: usize = 3;
pub const MOB_PALETTE_COUNT: usize = 4;
pub const MOB_PART_COUNT: usize = 7;
pub const MOB_PART_SIZE: usize = 8;
pub const MOB_MODEL_SCALE: f32 = 16.0;
pub const MOB_KIND_PART_COUNT_OFFSET: usize = 0;
pub const MOB_KIND_PALETTE_START_OFFSET: usize = 1;
pub const MOB_KIND_PART_START_OFFSET: usize = MOB_KIND_PALETTE_START_OFFSET + MOB_PALETTE_COUNT * 3;
pub const MOB_KIND_SIZE: usize = MOB_KIND_PART_START_OFFSET + MOB_PART_COUNT * MOB_PART_SIZE;
pub const MOB_PART_PALETTE_OFFSET: usize = 0;
pub const MOB_PART_ANIM_OFFSET: usize = 1;
pub const MOB_PART_MIN_X_OFFSET: usize = 2;
pub const MOB_PART_MIN_Y_OFFSET: usize = 3;
pub const MOB_PART_MIN_Z_OFFSET: usize = 4;
pub const MOB_PART_MAX_X_OFFSET: usize = 5;
pub const MOB_PART_MAX_Y_OFFSET: usize = 6;
pub const MOB_PART_MAX_Z_OFFSET: usize = 7;
pub const MOB_ANIM_STATIC: u8 = 0;
pub const MOB_ANIM_BOB: u8 = 1;
pub const MOB_ANIM_LEG_A: u8 = 2;
pub const MOB_ANIM_LEG_B: u8 = 3;

pub const MOB_RENDER_TABLE_START: usize = MOB_START + MOB_SLOT_COUNT * MOB_SLOT_SIZE;

pub const SCRATCH_START: usize = 320;
pub const SCRATCH_END: usize = 447;
pub const WORLD_START: usize = 448;
pub const SURFACE_MAP_SIZE: usize = WIDTH * HEIGHT;
pub const INTERACT_SCRATCH_COUNT: usize = 8;
pub const INTERACT_SCRATCH_START: usize = WORLD_START + WORLD_SIZE;
pub const INTERACT_SCRATCH_END: usize = INTERACT_SCRATCH_START + INTERACT_SCRATCH_COUNT - 1;
pub const SURFACE_HEIGHT_START: usize = INTERACT_SCRATCH_END + 1;
pub const SURFACE_BLOCK_START: usize = SURFACE_HEIGHT_START + SURFACE_MAP_SIZE;
pub const FRAME_WIDTH: usize = WIDTH;
pub const FRAME_HEIGHT: usize = HEIGHT;
pub const FRAMEBUFFER_STRIDE: usize = 3;
pub const FRAMEBUFFER_START: usize = SURFACE_BLOCK_START + SURFACE_MAP_SIZE;
pub const FRAMEBUFFER_SIZE: usize = FRAME_WIDTH * FRAME_HEIGHT * FRAMEBUFFER_STRIDE;
pub const DEFAULT_TAPE_SIZE: usize = 16384;

pub const INITIAL_SELECTED: u8 = GRASS;
pub const INITIAL_INVENTORY_COUNTS: [u8; BLOCK_COUNT] = [0, 12, 12, 12, 8, 8, 4, 8];

pub fn block_name(block_id: u8) -> &'static str {
    BLOCK_NAMES
        .get(block_id as usize)
        .copied()
        .unwrap_or("Unknown")
}

pub fn block_glyph(block_id: u8) -> char {
    BLOCK_GLYPHS.get(block_id as usize).copied().unwrap_or('?')
}

pub fn block_color(block_id: u8) -> (u8, u8, u8) {
    BLOCK_COLORS
        .get(block_id as usize)
        .copied()
        .unwrap_or((255, 0, 255))
}

pub fn world_index(x: usize, y: usize, z: usize) -> usize {
    z * WIDTH * HEIGHT + y * WIDTH + x
}

pub fn world_addr(x: usize, y: usize, z: usize) -> usize {
    WORLD_START + world_index(x, y, z)
}

pub fn surface_index(x: usize, y: usize) -> usize {
    y * WIDTH + x
}

pub fn surface_height_cell(x: usize, y: usize) -> usize {
    SURFACE_HEIGHT_START + surface_index(x, y)
}

pub fn surface_block_cell(x: usize, y: usize) -> usize {
    SURFACE_BLOCK_START + surface_index(x, y)
}

pub fn in_bounds(x: i32, y: i32, z: i32) -> bool {
    x >= 0 && y >= 0 && z >= 0 && x < WIDTH as i32 && y < HEIGHT as i32 && z < DEPTH as i32
}

pub fn world_in_bounds(x: i32, y: i32, z: i32) -> bool {
    let _ = (x, y);
    z >= 0 && z < DEPTH as i32
}

pub fn chunk_component_bytes(value: i32) -> (u8, u8) {
    let packed = value as i16 as u16;
    ((packed & 0x00FF) as u8, (packed >> 8) as u8)
}

pub fn inventory_cell(block_id: u8) -> usize {
    INVENTORY_START + block_id as usize
}

pub fn drop_slot_addr(slot_index: usize, field_offset: usize) -> usize {
    DROP_START + slot_index * DROP_SLOT_SIZE + field_offset
}

pub fn material_cell(block_id: u8, face: usize) -> usize {
    MATERIAL_TABLE_START + block_id as usize * FACE_COUNT + face
}

pub fn framebuffer_addr(x: usize, y: usize, channel: usize) -> usize {
    FRAMEBUFFER_START + (y * FRAME_WIDTH + x) * FRAMEBUFFER_STRIDE + channel
}

pub fn mob_slot_addr(slot_index: usize, field_offset: usize) -> usize {
    MOB_START + slot_index * MOB_SLOT_SIZE + field_offset
}

pub fn mob_kind_addr(mob_kind: u8) -> usize {
    MOB_RENDER_TABLE_START + mob_kind as usize * MOB_KIND_SIZE
}

pub fn mob_palette_cell(mob_kind: u8, palette_index: usize, channel: usize) -> usize {
    mob_kind_addr(mob_kind) + MOB_KIND_PALETTE_START_OFFSET + palette_index * 3 + channel
}

pub fn mob_part_cell(mob_kind: u8, part_index: usize, field_offset: usize) -> usize {
    mob_kind_addr(mob_kind) + MOB_KIND_PART_START_OFFSET + part_index * MOB_PART_SIZE + field_offset
}

pub fn texture_filename(material_id: u8) -> &'static str {
    TEXTURE_FILENAMES
        .get(material_id as usize)
        .copied()
        .unwrap_or("missing.png")
}

pub fn material_name(material_id: u8) -> &'static str {
    MATERIAL_NAMES
        .get(material_id as usize)
        .copied()
        .unwrap_or("unknown")
}

pub fn mob_name(mob_kind: u8) -> &'static str {
    MOB_NAMES
        .get(mob_kind as usize)
        .copied()
        .unwrap_or("Unknown")
}

pub fn mob_color(mob_kind: u8) -> (u8, u8, u8) {
    MOB_COLORS
        .get(mob_kind as usize)
        .copied()
        .unwrap_or((255, 0, 255))
}

pub fn chunk_origin(chunk_x: i32, chunk_y: i32) -> (i32, i32) {
    (chunk_x * WIDTH as i32, chunk_y * HEIGHT as i32)
}

pub fn world_to_chunk(x: i32, y: i32) -> Option<(i32, i32, usize, usize)> {
    Some((
        x.div_euclid(WIDTH as i32),
        y.div_euclid(HEIGHT as i32),
        x.rem_euclid(WIDTH as i32) as usize,
        y.rem_euclid(HEIGHT as i32) as usize,
    ))
}

#[cfg(test)]
mod tests {
    use super::{HEIGHT, WIDTH, world_in_bounds, world_to_chunk};

    #[test]
    fn world_to_chunk_supports_negative_world_coords() {
        assert_eq!(
            world_to_chunk(-1, -1),
            Some((-1, -1, WIDTH - 1, HEIGHT - 1))
        );
        assert_eq!(world_to_chunk(16, -17), Some((1, -2, 0, HEIGHT - 1)));
    }

    #[test]
    fn world_in_bounds_only_limits_vertical_axis() {
        assert!(world_in_bounds(-128, 4096, 0));
        assert!(world_in_bounds(8192, -2048, 15));
        assert!(!world_in_bounds(0, 0, -1));
        assert!(!world_in_bounds(0, 0, 16));
    }
}
