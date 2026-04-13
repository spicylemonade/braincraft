use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use crate::bf_vm::BrainfuckVm;
use crate::protocol::{
    ACTION, ACTION_BREAK, ACTION_LOAD_CHUNK, ACTION_NONE, ACTION_PLACE, ACTION_QUIT, ACTION_SELECT,
    ACTION_X, ACTION_Y, ACTION_Z, AIR, AMBIENT_LEVEL, BLOCK_COUNT, CURRENT_CHUNK_X,
    CURRENT_CHUNK_X_HI, CURRENT_CHUNK_Y, CURRENT_CHUNK_Y_HI, DAY_PHASE, DEPTH, DIRTY,
    DROP_ACTIVE_OFFSET, DROP_AGE_OFFSET, DROP_BLOCK_OFFSET, DROP_SLOT_COUNT, DROP_X_OFFSET,
    DROP_Y_OFFSET, DROP_Z_OFFSET, FACE_COUNT, FRAMEBUFFER_SIZE, FRAMEBUFFER_START, HEIGHT,
    INPUT_ATTACK, INPUT_BACK, INPUT_FORWARD, INPUT_JUMP, INPUT_LEFT, INPUT_RIGHT, INPUT_SPRINT,
    LAST_RESULT, MOB_ACTIVE_OFFSET, MOB_DIR_OFFSET, MOB_GAIT_OFFSET, MOB_HP_OFFSET, MOB_KIND_COUNT,
    MOB_KIND_OFFSET, MOB_KIND_PART_COUNT_OFFSET, MOB_PALETTE_COUNT, MOB_PART_ANIM_OFFSET,
    MOB_PART_COUNT, MOB_PART_MAX_X_OFFSET, MOB_PART_MAX_Y_OFFSET, MOB_PART_MAX_Z_OFFSET,
    MOB_PART_MIN_X_OFFSET, MOB_PART_MIN_Y_OFFSET, MOB_PART_MIN_Z_OFFSET, MOB_PART_PALETTE_OFFSET,
    MOB_SLOT_COUNT, MOB_TIMER_OFFSET, MOB_X_OFFSET, MOB_Y_OFFSET, MOB_Z_OFFSET, MOVE_INTENT,
    PLAYER_GROUNDED, PLAYER_X, PLAYER_Y, PLAYER_Z, RENDER_MODE, RENDER_REQUEST, REQUEST_BLOCK,
    REQUEST_CHUNK_X, REQUEST_CHUNK_X_HI, REQUEST_CHUNK_Y, REQUEST_CHUNK_Y_HI, RESULT_LOAD_CHUNK,
    RUNNING, SELECTED, SPAWN_CHUNK_X, SPAWN_CHUNK_Y, SURFACE_BLOCK_START,
    SURFACE_HEIGHT_START, SURFACE_MAP_SIZE, TICK_DONE, VIEW_DIR, WIDTH, WORLD_SIZE, WORLD_START,
    block_name, chunk_component_bytes, chunk_origin, drop_slot_addr, inventory_cell, material_cell,
    mob_kind_addr, mob_palette_cell, mob_part_cell, mob_slot_addr, world_in_bounds, world_index,
    world_to_chunk,
};

pub type ChunkCoords = (i32, i32);
const VM_STEP_BUDGET: usize = 150_000_000;

#[derive(Debug, Clone, Copy)]
pub struct Inventory {
    counts: [u8; BLOCK_COUNT],
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            counts: [0; BLOCK_COUNT],
        }
    }
}

impl Inventory {
    pub fn count(&self, block_id: u8) -> u8 {
        self.counts.get(block_id as usize).copied().unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DropSlot {
    pub active: bool,
    pub block_id: u8,
    pub x: u8,
    pub y: u8,
    pub z: u8,
    pub age: u8,
}

impl DropSlot {
    pub fn world_position(&self, chunk: ChunkCoords) -> (i32, i32, i32) {
        let (origin_x, origin_y) = chunk_origin(chunk.0, chunk.1);
        (
            origin_x + self.x as i32,
            origin_y + self.y as i32,
            self.z as i32,
        )
    }
}

#[derive(Debug, Clone)]
struct ChunkSnapshot {
    blocks: Vec<u8>,
    surface_heights: Vec<u8>,
    surface_blocks: Vec<u8>,
    drops: Vec<DropSlot>,
    mobs: Vec<MobSlot>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MobSlot {
    pub active: bool,
    pub kind: u8,
    pub x: u8,
    pub y: u8,
    pub z: u8,
    pub dir: u8,
    pub timer: u8,
    pub gait: u8,
    pub hp: u8,
}

impl MobSlot {
    pub fn world_position(&self, chunk: ChunkCoords) -> (i32, i32, i32) {
        let (origin_x, origin_y) = chunk_origin(chunk.0, chunk.1);
        (
            origin_x + self.x as i32,
            origin_y + self.y as i32,
            self.z as i32,
        )
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MobRenderPart {
    pub palette_slot: u8,
    pub anim_group: u8,
    pub min: [u8; 3],
    pub max: [u8; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct MobRenderKind {
    pub part_count: u8,
    pub palettes: [[u8; 3]; MOB_PALETTE_COUNT],
    pub parts: [MobRenderPart; MOB_PART_COUNT],
}

impl Default for MobRenderKind {
    fn default() -> Self {
        Self {
            part_count: 0,
            palettes: [[0; 3]; MOB_PALETTE_COUNT],
            parts: [MobRenderPart::default(); MOB_PART_COUNT],
        }
    }
}

pub struct BraincraftCore {
    vm: BrainfuckVm,
    world: Vec<u8>,
    surface_heights: Vec<u8>,
    surface_blocks: Vec<u8>,
    pub framebuffer: Vec<u8>,
    drops: Vec<DropSlot>,
    mobs: Vec<MobSlot>,
    chunk_cache: HashMap<ChunkCoords, ChunkSnapshot>,
    materials: [[u8; FACE_COUNT]; BLOCK_COUNT],
    mob_render_kinds: [MobRenderKind; MOB_KIND_COUNT],
    current_chunk: ChunkCoords,
    pub running: bool,
    pub selected_block: u8,
    pub inventory: Inventory,
    pub dirty: bool,
    pub last_result: u8,
    pub day_phase: u8,
    pub ambient_level: u8,
    player_local: (u8, u8, u8),
    pub player_grounded: bool,
}

impl BraincraftCore {
    pub fn load(path: &Path) -> Result<Self> {
        let vm = BrainfuckVm::from_path(path)?;
        let mut core = Self {
            vm,
            world: vec![AIR; WORLD_SIZE],
            surface_heights: vec![0; SURFACE_MAP_SIZE],
            surface_blocks: vec![AIR; SURFACE_MAP_SIZE],
            framebuffer: vec![0; FRAMEBUFFER_SIZE],
            drops: vec![DropSlot::default(); DROP_SLOT_COUNT],
            mobs: vec![MobSlot::default(); MOB_SLOT_COUNT],
            chunk_cache: HashMap::new(),
            materials: [[0; FACE_COUNT]; BLOCK_COUNT],
            mob_render_kinds: [MobRenderKind::default(); MOB_KIND_COUNT],
            current_chunk: (SPAWN_CHUNK_X as i32, SPAWN_CHUNK_Y as i32),
            running: true,
            selected_block: 0,
            inventory: Inventory::default(),
            dirty: false,
            last_result: 0,
            day_phase: 0,
            ambient_level: 0,
            player_local: (0, 0, 0),
            player_grounded: false,
        };
        core.run_until_tick(true)?;
        Ok(core)
    }

    #[allow(dead_code)]
    pub fn ensure_chunk_window(&mut self, center: ChunkCoords, radius: i32) -> Result<()> {
        for chunk_y in (center.1 - radius)..=(center.1 + radius) {
            for chunk_x in (center.0 - radius)..=(center.0 + radius) {
                if !self.chunk_cache.contains_key(&(chunk_x, chunk_y))
                    && self.current_chunk != (chunk_x, chunk_y)
                {
                    self.ensure_chunk_loaded((chunk_x, chunk_y))?;
                }
            }
        }
        self.ensure_chunk_loaded(center)?;
        Ok(())
    }

    pub fn preload_chunk_window_step(&mut self, center: ChunkCoords, radius: i32) -> Result<bool> {
        let mut best: Option<(i32, ChunkCoords)> = None;
        for chunk_y in (center.1 - radius)..=(center.1 + radius) {
            for chunk_x in (center.0 - radius)..=(center.0 + radius) {
                let coords = (chunk_x, chunk_y);
                if coords == self.current_chunk || self.chunk_cache.contains_key(&coords) {
                    continue;
                }
                let distance = (chunk_x - center.0).abs() + (chunk_y - center.1).abs();
                if best.is_none_or(|(best_distance, best_coords)| {
                    distance < best_distance
                        || (distance == best_distance
                            && (chunk_y, chunk_x) < (best_coords.1, best_coords.0))
                }) {
                    best = Some((distance, coords));
                }
            }
        }

        if let Some((_, coords)) = best {
            let active_before = self.current_chunk;
            self.ensure_chunk_loaded(coords)?;
            if self.current_chunk != active_before {
                self.ensure_chunk_loaded(active_before)?;
            }
            return Ok(true);
        }
        Ok(false)
    }

    pub fn current_chunk_coords(&self) -> ChunkCoords {
        self.current_chunk
    }

    pub fn current_chunk_origin(&self) -> (i32, i32) {
        chunk_origin(self.current_chunk.0, self.current_chunk.1)
    }

    pub fn set_render_mode(&mut self, mode: u8) -> Result<()> {
        self.vm.set_cell(RENDER_MODE, mode);
        self.vm.set_cell(RENDER_REQUEST, 1);
        self.send_action(ACTION_NONE, None, None)?;
        Ok(())
    }

    pub fn request_brainfuck_frame(&mut self) {
        self.vm.set_cell(RENDER_REQUEST, 1);
    }

    pub fn set_input_state(
        &mut self,
        forward: bool,
        back: bool,
        left: bool,
        right: bool,
        jump: bool,
        sprint: bool,
        attack: bool,
        view_dir: u8,
        move_intent: u8,
    ) {
        self.vm.set_cell(INPUT_FORWARD, u8::from(forward));
        self.vm.set_cell(INPUT_BACK, u8::from(back));
        self.vm.set_cell(INPUT_LEFT, u8::from(left));
        self.vm.set_cell(INPUT_RIGHT, u8::from(right));
        self.vm.set_cell(INPUT_JUMP, u8::from(jump));
        self.vm.set_cell(INPUT_SPRINT, u8::from(sprint));
        self.vm.set_cell(INPUT_ATTACK, u8::from(attack));
        self.vm.set_cell(VIEW_DIR, view_dir);
        self.vm.set_cell(MOVE_INTENT, move_intent);
    }

    pub fn tick_inputs(&mut self) -> Result<()> {
        self.normalize_player_chunk_transition()?;
        self.send_action(ACTION_NONE, None, None)?;
        self.normalize_player_chunk_transition()?;
        self.stabilize_player_height_against_surface();
        Ok(())
    }

    pub fn player_cell_world(&self) -> (i32, i32, i32) {
        let (origin_x, origin_y) = self.current_chunk_origin();
        (
            origin_x + self.player_local.0 as i32,
            origin_y + self.player_local.1 as i32,
            self.player_local.2 as i32,
        )
    }

    pub fn player_world_position(&self) -> (f32, f32, f32) {
        let (x, y, z) = self.player_cell_world();
        (x as f32 + 0.5, y as f32 + 0.5, z as f32)
    }

    pub fn tick_player_position_world(&mut self, cell: (i32, i32, i32)) -> Result<()> {
        if !world_in_bounds(cell.0, cell.1, cell.2) {
            return Ok(());
        }
        let Some((chunk_x, chunk_y, local_x, local_y)) = world_to_chunk(cell.0, cell.1) else {
            return Ok(());
        };
        self.ensure_chunk_loaded((chunk_x, chunk_y))?;
        self.set_player_position_local((local_x, local_y, cell.2 as usize));
        self.send_action(ACTION_NONE, None, None)?;
        self.normalize_player_chunk_transition()?;
        self.stabilize_player_height_against_surface();
        Ok(())
    }
    fn standing_height_local(&self, x: usize, y: usize) -> u8 {
        let index = y * WIDTH + x;
        let top = self.surface_heights.get(index).copied().unwrap_or(0);
        let block = self.surface_blocks.get(index).copied().unwrap_or(AIR);
        if block == AIR {
            0
        } else if top as usize >= DEPTH - 1 {
            top
        } else {
            top.saturating_add(1)
        }
    }

    pub fn select_block(&mut self, block_id: u8) -> Result<u8> {
        self.send_action(ACTION_SELECT, None, Some(block_id))
    }

    pub fn break_block_world(&mut self, target: (i32, i32, i32)) -> Result<u8> {
        if !world_in_bounds(target.0, target.1, target.2) {
            return Ok(self.last_result);
        }
        let Some((chunk_x, chunk_y, local_x, local_y)) = world_to_chunk(target.0, target.1) else {
            return Ok(self.last_result);
        };
        let player_chunk = self.current_chunk;
        self.ensure_chunk_loaded((chunk_x, chunk_y))?;
        let result = self.send_action(
            ACTION_BREAK,
            Some((local_x, local_y, target.2 as usize)),
            None,
        )?;
        if self.current_chunk != player_chunk {
            self.ensure_chunk_loaded(player_chunk)?;
        }
        Ok(result)
    }

    pub fn place_block_world(&mut self, target: (i32, i32, i32)) -> Result<u8> {
        if !world_in_bounds(target.0, target.1, target.2) {
            return Ok(self.last_result);
        }
        if self.inventory.count(self.selected_block) == 0 {
            return Ok(self.last_result);
        }
        let Some((chunk_x, chunk_y, local_x, local_y)) = world_to_chunk(target.0, target.1) else {
            return Ok(self.last_result);
        };
        let player_chunk = self.current_chunk;
        self.ensure_chunk_loaded((chunk_x, chunk_y))?;
        let result = self.send_action(
            ACTION_PLACE,
            Some((local_x, local_y, target.2 as usize)),
            None,
        )?;
        if self.current_chunk != player_chunk {
            self.ensure_chunk_loaded(player_chunk)?;
        }
        Ok(result)
    }

    pub fn quit(&mut self) -> Result<u8> {
        self.send_action(ACTION_QUIT, None, None)
    }

    pub fn block_at_usize(&self, x: usize, y: usize, z: usize) -> u8 {
        self.world[world_index(x, y, z)]
    }

    pub fn block_at_world(&self, x: i32, y: i32, z: i32) -> u8 {
        if z < 0 || z >= DEPTH as i32 {
            return AIR;
        }
        let Some((chunk_x, chunk_y, local_x, local_y)) = world_to_chunk(x, y) else {
            return AIR;
        };
        let local_index = world_index(local_x, local_y, z as usize);
        if self.current_chunk == (chunk_x, chunk_y) {
            return self.world[local_index];
        }
        self.chunk_cache
            .get(&(chunk_x, chunk_y))
            .and_then(|snapshot| snapshot.blocks.get(local_index))
            .copied()
            .unwrap_or(AIR)
    }

    pub fn is_solid_world(&self, x: i32, y: i32, z: i32) -> bool {
        self.block_at_world(x, y, z) != AIR
    }

    pub fn highest_solid_z_world(&self, x: i32, y: i32) -> usize {
        for z in (0..DEPTH).rev() {
            if self.block_at_world(x, y, z as i32) != AIR {
                return z;
            }
        }
        0
    }

    pub fn selection_name(&self) -> &'static str {
        block_name(self.selected_block)
    }

    pub fn active_drop_count(&self) -> usize {
        self.drops.iter().filter(|drop| drop.active).count()
    }

    pub fn active_mob_count(&self) -> usize {
        self.mobs.iter().filter(|mob| mob.active).count()
    }

    pub fn material_for_face(&self, block_id: u8, face: usize) -> u8 {
        self.materials
            .get(block_id as usize)
            .and_then(|faces| faces.get(face))
            .copied()
            .unwrap_or(0)
    }

    pub fn mob_render_kind(&self, mob_kind: u8) -> MobRenderKind {
        self.mob_render_kinds
            .get(mob_kind as usize)
            .copied()
            .unwrap_or_default()
    }

    pub fn for_each_active_mob_in_window<F>(
        &self,
        center: ChunkCoords,
        radius: i32,
        mut callback: F,
    ) where
        F: FnMut(ChunkCoords, MobSlot),
    {
        for chunk_y in (center.1 - radius)..=(center.1 + radius) {
            for chunk_x in (center.0 - radius)..=(center.0 + radius) {
                let coords = (chunk_x, chunk_y);
                if coords == self.current_chunk {
                    for mob in &self.mobs {
                        if mob.active {
                            callback(coords, *mob);
                        }
                    }
                } else if let Some(snapshot) = self.chunk_cache.get(&coords) {
                    for mob in &snapshot.mobs {
                        if mob.active {
                            callback(coords, *mob);
                        }
                    }
                }
            }
        }
    }

    pub fn for_each_active_drop_in_window<F>(
        &self,
        center: ChunkCoords,
        radius: i32,
        mut callback: F,
    ) where
        F: FnMut(ChunkCoords, DropSlot),
    {
        for chunk_y in (center.1 - radius)..=(center.1 + radius) {
            for chunk_x in (center.0 - radius)..=(center.0 + radius) {
                let coords = (chunk_x, chunk_y);
                if coords == self.current_chunk {
                    for drop in &self.drops {
                        if drop.active {
                            callback(coords, *drop);
                        }
                    }
                } else if let Some(snapshot) = self.chunk_cache.get(&coords) {
                    for drop in &snapshot.drops {
                        if drop.active {
                            callback(coords, *drop);
                        }
                    }
                }
            }
        }
    }

    pub fn for_each_solid_block_in_window<F>(
        &self,
        center: ChunkCoords,
        radius: i32,
        mut callback: F,
    ) where
        F: FnMut(i32, i32, i32, u8),
    {
        for chunk_y in (center.1 - radius)..=(center.1 + radius) {
            for chunk_x in (center.0 - radius)..=(center.0 + radius) {
                let coords = (chunk_x, chunk_y);
                let Some(blocks) = (if coords == self.current_chunk {
                    Some(self.world.as_slice())
                } else {
                    self.chunk_cache
                        .get(&coords)
                        .map(|snapshot| snapshot.blocks.as_slice())
                }) else {
                    continue;
                };
                let (origin_x, origin_y) = chunk_origin(chunk_x, chunk_y);
                for z in 0..DEPTH {
                    for y in 0..HEIGHT {
                        for x in 0..WIDTH {
                            let block = blocks[world_index(x, y, z)];
                            if block != AIR {
                                callback(origin_x + x as i32, origin_y + y as i32, z as i32, block);
                            }
                        }
                    }
                }
            }
        }
    }

    fn send_action(
        &mut self,
        action: u8,
        target: Option<(usize, usize, usize)>,
        request_block: Option<u8>,
    ) -> Result<u8> {
        if self.vm.halted() {
            return Ok(self.last_result);
        }

        self.vm.set_cell(ACTION, action);
        if let Some((x, y, z)) = target {
            self.vm.set_cell(ACTION_X, x as u8);
            self.vm.set_cell(ACTION_Y, y as u8);
            self.vm.set_cell(ACTION_Z, z as u8);
        }
        if let Some(block_id) = request_block {
            self.vm.set_cell(REQUEST_BLOCK, block_id);
        }

        self.run_until_tick(false)?;
        Ok(self.last_result)
    }

    fn normalize_player_chunk_transition(&mut self) -> Result<()> {
        let mut chunk = self.current_chunk;
        let mut x = self.player_local.0 as i32;
        let mut y = self.player_local.1 as i32;
        let z = self.player_local.2;
        let mut changed_chunk = false;

        if x == u8::MAX as i32 {
            chunk.0 -= 1;
            x = WIDTH as i32 - 1;
            changed_chunk = true;
        } else if x >= WIDTH as i32 {
            chunk.0 += 1;
            x -= WIDTH as i32;
            changed_chunk = true;
        }

        if y == u8::MAX as i32 {
            chunk.1 -= 1;
            y = HEIGHT as i32 - 1;
            changed_chunk = true;
        } else if y >= HEIGHT as i32 {
            chunk.1 += 1;
            y -= HEIGHT as i32;
            changed_chunk = true;
        }

        if changed_chunk {
            self.ensure_chunk_loaded(chunk)?;
        }

        self.vm.set_cell(PLAYER_X, x as u8);
        self.vm.set_cell(PLAYER_Y, y as u8);
        self.vm.set_cell(PLAYER_Z, z);
        self.player_local = (x as u8, y as u8, z);
        Ok(())
    }

    fn ensure_chunk_loaded(&mut self, coords: ChunkCoords) -> Result<()> {
        if self.current_chunk == coords {
            return Ok(());
        }
        self.cache_active_chunk();
        if let Some(snapshot) = self.chunk_cache.get(&coords).cloned() {
            self.restore_cached_chunk(coords, snapshot);
            return Ok(());
        }
        self.load_generated_chunk(coords)
    }

    fn write_request_chunk_cells(&mut self, coords: ChunkCoords) {
        let (chunk_x_lo, chunk_x_hi) = chunk_component_bytes(coords.0);
        let (chunk_y_lo, chunk_y_hi) = chunk_component_bytes(coords.1);
        self.vm.set_cell(REQUEST_CHUNK_X, chunk_x_lo);
        self.vm.set_cell(REQUEST_CHUNK_X_HI, chunk_x_hi);
        self.vm.set_cell(REQUEST_CHUNK_Y, chunk_y_lo);
        self.vm.set_cell(REQUEST_CHUNK_Y_HI, chunk_y_hi);
    }

    fn write_current_chunk_cells(&mut self, coords: ChunkCoords) {
        let (chunk_x_lo, chunk_x_hi) = chunk_component_bytes(coords.0);
        let (chunk_y_lo, chunk_y_hi) = chunk_component_bytes(coords.1);
        self.vm.set_cell(CURRENT_CHUNK_X, chunk_x_lo);
        self.vm.set_cell(CURRENT_CHUNK_X_HI, chunk_x_hi);
        self.vm.set_cell(CURRENT_CHUNK_Y, chunk_y_lo);
        self.vm.set_cell(CURRENT_CHUNK_Y_HI, chunk_y_hi);
    }

    fn load_generated_chunk(&mut self, coords: ChunkCoords) -> Result<()> {
        self.current_chunk = coords;
        self.write_request_chunk_cells(coords);
        self.send_action(ACTION_LOAD_CHUNK, None, None)?;
        self.current_chunk = coords;
        Ok(())
    }

    fn restore_cached_chunk(&mut self, coords: ChunkCoords, snapshot: ChunkSnapshot) {
        for (index, block) in snapshot.blocks.iter().enumerate() {
            self.vm.set_cell(WORLD_START + index, *block);
        }
        self.write_surface_maps(&snapshot.surface_heights, &snapshot.surface_blocks);
        self.write_drop_slots(&snapshot.drops);
        self.write_mob_slots(&snapshot.mobs);
        self.write_current_chunk_cells(coords);
        self.write_request_chunk_cells(coords);
        self.world = snapshot.blocks;
        self.surface_heights = snapshot.surface_heights;
        self.surface_blocks = snapshot.surface_blocks;
        self.drops = snapshot.drops;
        self.mobs = snapshot.mobs;
        self.current_chunk = coords;
        self.last_result = RESULT_LOAD_CHUNK;
        self.dirty = false;
    }

    fn write_drop_slots(&mut self, drops: &[DropSlot]) {
        for slot_index in 0..DROP_SLOT_COUNT {
            let drop = drops.get(slot_index).copied().unwrap_or_default();
            self.vm.set_cell(
                drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET),
                u8::from(drop.active),
            );
            self.vm
                .set_cell(drop_slot_addr(slot_index, DROP_BLOCK_OFFSET), drop.block_id);
            self.vm
                .set_cell(drop_slot_addr(slot_index, DROP_X_OFFSET), drop.x);
            self.vm
                .set_cell(drop_slot_addr(slot_index, DROP_Y_OFFSET), drop.y);
            self.vm
                .set_cell(drop_slot_addr(slot_index, DROP_Z_OFFSET), drop.z);
            self.vm
                .set_cell(drop_slot_addr(slot_index, DROP_AGE_OFFSET), drop.age);
        }
    }

    fn write_surface_maps(&mut self, heights: &[u8], blocks: &[u8]) {
        for index in 0..SURFACE_MAP_SIZE {
            self.vm.set_cell(
                SURFACE_HEIGHT_START + index,
                heights.get(index).copied().unwrap_or(0),
            );
            self.vm.set_cell(
                SURFACE_BLOCK_START + index,
                blocks.get(index).copied().unwrap_or(AIR),
            );
        }
    }

    fn write_mob_slots(&mut self, mobs: &[MobSlot]) {
        for slot_index in 0..MOB_SLOT_COUNT {
            let mob = mobs.get(slot_index).copied().unwrap_or_default();
            self.vm.set_cell(
                mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET),
                u8::from(mob.active),
            );
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_KIND_OFFSET), mob.kind);
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_X_OFFSET), mob.x);
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_Y_OFFSET), mob.y);
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_Z_OFFSET), mob.z);
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_DIR_OFFSET), mob.dir);
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_TIMER_OFFSET), mob.timer);
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_GAIT_OFFSET), mob.gait);
            self.vm
                .set_cell(mob_slot_addr(slot_index, MOB_HP_OFFSET), mob.hp);
        }
    }

    fn run_until_tick(&mut self, force_world_refresh: bool) -> Result<()> {
        self.vm.set_cell(TICK_DONE, 0);
        self.vm.run_until(
            |vm| vm.get_cell(TICK_DONE) != 0 || vm.halted(),
            VM_STEP_BUDGET,
        )?;
        self.refresh_scalars();
        self.refresh_drops();
        self.refresh_mobs();
        self.refresh_materials();
        self.refresh_mob_render_kinds();
        self.refresh_surface_maps();
        self.refresh_framebuffer();
        if force_world_refresh || self.dirty || self.world.iter().all(|&block| block == AIR) {
            self.refresh_world();
        }
        self.cache_active_chunk();
        Ok(())
    }

    fn refresh_scalars(&mut self) {
        self.running = self.vm.get_cell(RUNNING) != 0 && !self.vm.halted();
        self.selected_block = self.vm.get_cell(SELECTED);
        let mut counts = [0u8; BLOCK_COUNT];
        for block_id in 0..BLOCK_COUNT {
            counts[block_id] = self.vm.get_cell(inventory_cell(block_id as u8));
        }
        self.inventory = Inventory { counts };
        self.dirty = self.vm.get_cell(DIRTY) != 0;
        self.last_result = self.vm.get_cell(LAST_RESULT);
        self.day_phase = self.vm.get_cell(DAY_PHASE);
        self.ambient_level = self.vm.get_cell(AMBIENT_LEVEL);
        self.player_local = (
            self.vm.get_cell(PLAYER_X),
            self.vm.get_cell(PLAYER_Y),
            self.vm.get_cell(PLAYER_Z),
        );
        self.player_grounded = self.vm.get_cell(PLAYER_GROUNDED) != 0;
    }

    fn refresh_drops(&mut self) {
        self.drops = (0..DROP_SLOT_COUNT)
            .map(|slot_index| DropSlot {
                active: self
                    .vm
                    .get_cell(drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET))
                    != 0,
                block_id: self
                    .vm
                    .get_cell(drop_slot_addr(slot_index, DROP_BLOCK_OFFSET)),
                x: self.vm.get_cell(drop_slot_addr(slot_index, DROP_X_OFFSET)),
                y: self.vm.get_cell(drop_slot_addr(slot_index, DROP_Y_OFFSET)),
                z: self.vm.get_cell(drop_slot_addr(slot_index, DROP_Z_OFFSET)),
                age: self
                    .vm
                    .get_cell(drop_slot_addr(slot_index, DROP_AGE_OFFSET)),
            })
            .collect();
    }

    fn refresh_mobs(&mut self) {
        self.mobs = (0..MOB_SLOT_COUNT)
            .map(|slot_index| MobSlot {
                active: self
                    .vm
                    .get_cell(mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET))
                    != 0,
                kind: self.vm.get_cell(mob_slot_addr(slot_index, MOB_KIND_OFFSET)),
                x: self.vm.get_cell(mob_slot_addr(slot_index, MOB_X_OFFSET)),
                y: self.vm.get_cell(mob_slot_addr(slot_index, MOB_Y_OFFSET)),
                z: self.vm.get_cell(mob_slot_addr(slot_index, MOB_Z_OFFSET)),
                dir: self.vm.get_cell(mob_slot_addr(slot_index, MOB_DIR_OFFSET)),
                timer: self
                    .vm
                    .get_cell(mob_slot_addr(slot_index, MOB_TIMER_OFFSET)),
                gait: self.vm.get_cell(mob_slot_addr(slot_index, MOB_GAIT_OFFSET)),
                hp: self.vm.get_cell(mob_slot_addr(slot_index, MOB_HP_OFFSET)),
            })
            .collect();
    }

    fn refresh_materials(&mut self) {
        for block_id in 0..BLOCK_COUNT {
            for face in 0..FACE_COUNT {
                self.materials[block_id][face] =
                    self.vm.get_cell(material_cell(block_id as u8, face));
            }
        }
    }

    fn refresh_mob_render_kinds(&mut self) {
        for mob_kind in 0..MOB_KIND_COUNT {
            let mob_kind_u8 = mob_kind as u8;
            let mut render_kind = MobRenderKind {
                part_count: self
                    .vm
                    .get_cell(mob_kind_addr(mob_kind_u8) + MOB_KIND_PART_COUNT_OFFSET),
                ..MobRenderKind::default()
            };
            for palette_index in 0..MOB_PALETTE_COUNT {
                for channel in 0..3 {
                    render_kind.palettes[palette_index][channel] = self
                        .vm
                        .get_cell(mob_palette_cell(mob_kind_u8, palette_index, channel));
                }
            }
            for part_index in 0..MOB_PART_COUNT {
                render_kind.parts[part_index] = MobRenderPart {
                    palette_slot: self.vm.get_cell(mob_part_cell(
                        mob_kind_u8,
                        part_index,
                        MOB_PART_PALETTE_OFFSET,
                    )),
                    anim_group: self.vm.get_cell(mob_part_cell(
                        mob_kind_u8,
                        part_index,
                        MOB_PART_ANIM_OFFSET,
                    )),
                    min: [
                        self.vm.get_cell(mob_part_cell(
                            mob_kind_u8,
                            part_index,
                            MOB_PART_MIN_X_OFFSET,
                        )),
                        self.vm.get_cell(mob_part_cell(
                            mob_kind_u8,
                            part_index,
                            MOB_PART_MIN_Y_OFFSET,
                        )),
                        self.vm.get_cell(mob_part_cell(
                            mob_kind_u8,
                            part_index,
                            MOB_PART_MIN_Z_OFFSET,
                        )),
                    ],
                    max: [
                        self.vm.get_cell(mob_part_cell(
                            mob_kind_u8,
                            part_index,
                            MOB_PART_MAX_X_OFFSET,
                        )),
                        self.vm.get_cell(mob_part_cell(
                            mob_kind_u8,
                            part_index,
                            MOB_PART_MAX_Y_OFFSET,
                        )),
                        self.vm.get_cell(mob_part_cell(
                            mob_kind_u8,
                            part_index,
                            MOB_PART_MAX_Z_OFFSET,
                        )),
                    ],
                };
            }
            self.mob_render_kinds[mob_kind] = render_kind;
        }
    }

    fn refresh_world(&mut self) {
        self.world = self.vm.snapshot(WORLD_START, WORLD_SIZE);
    }

    fn refresh_surface_maps(&mut self) {
        self.surface_heights = self.vm.snapshot(SURFACE_HEIGHT_START, SURFACE_MAP_SIZE);
        self.surface_blocks = self.vm.snapshot(SURFACE_BLOCK_START, SURFACE_MAP_SIZE);
    }

    fn refresh_framebuffer(&mut self) {
        self.framebuffer = self.vm.snapshot(FRAMEBUFFER_START, FRAMEBUFFER_SIZE);
    }

    fn cache_active_chunk(&mut self) {
        self.chunk_cache.insert(
            self.current_chunk,
            ChunkSnapshot {
                blocks: self.world.clone(),
                surface_heights: self.surface_heights.clone(),
                surface_blocks: self.surface_blocks.clone(),
                drops: self.drops.clone(),
                mobs: self.mobs.clone(),
            },
        );
    }

    fn set_player_position_local(&mut self, cell: (usize, usize, usize)) {
        self.vm.set_cell(PLAYER_X, cell.0 as u8);
        self.vm.set_cell(PLAYER_Y, cell.1 as u8);
        self.vm.set_cell(PLAYER_Z, cell.2 as u8);
        self.player_local = (cell.0 as u8, cell.1 as u8, cell.2 as u8);
    }
    fn stabilize_player_height_against_surface(&mut self) {
        let x = self.player_local.0 as usize;
        let y = self.player_local.1 as usize;
        if x >= WIDTH || y >= HEIGHT {
            return;
        }

        let standing_height = self.standing_height_local(x, y);
        let z = self.player_local.2;
        if z as usize >= DEPTH || z < standing_height {
            self.vm.set_cell(PLAYER_Z, standing_height);
            self.vm.set_cell(PLAYER_GROUNDED, 1);
            self.player_local.2 = standing_height;
            self.player_grounded = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use anyhow::Result;

    use super::BraincraftCore;
    use crate::protocol::{
        AIR, DIRT, PLACEABLE_BLOCKS, RESULT_BREAK, RESULT_LOAD_CHUNK, RESULT_PLACE, RESULT_QUIT,
        RESULT_SELECT, WIDTH, WORLD_BLOCK_HEIGHT, WORLD_BLOCK_WIDTH,
    };

    fn game_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("game.bf")
    }

    fn find_surface_target(
        core: &BraincraftCore,
    ) -> Option<((i32, i32, i32), (i32, i32, i32), u8)> {
        let (origin_x, origin_y) = core.current_chunk_origin();
        for y in 0..crate::protocol::HEIGHT {
            for x in 0..crate::protocol::WIDTH {
                let world_x = origin_x + x as i32;
                let world_y = origin_y + y as i32;
                let z = core.highest_solid_z_world(world_x, world_y);
                if z >= crate::protocol::DEPTH - 1 {
                    continue;
                }
                let block = core.block_at_usize(x, y, z);
                let above = core.block_at_usize(x, y, z + 1);
                if block != AIR
                    && above == AIR
                    && (z == 0 || core.block_at_usize(x, y, z - 1) != AIR)
                {
                    return Some((
                        (world_x, world_y, z as i32),
                        (world_x, world_y, z as i32 + 1),
                        block,
                    ));
                }
            }
        }
        None
    }

    fn find_side_place_target(
        core: &BraincraftCore,
        anchor: (i32, i32, i32),
    ) -> Option<(i32, i32, i32)> {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let target = (anchor.0 + dx, anchor.1 + dy, anchor.2);
            if core.block_at_world(target.0, target.1, target.2) == AIR {
                return Some(target);
            }
        }
        None
    }

    #[test]
    fn core_matches_chunked_smoke_behaviour() -> Result<()> {
        let mut core = BraincraftCore::load(&game_path())?;
        let Some((break_target, place_target, broken_block)) = find_surface_target(&core) else {
            panic!("expected a breakable surface block");
        };

        assert!(core.running);
        assert!(PLACEABLE_BLOCKS.contains(&broken_block));
        assert_eq!(
            core.block_at_world(place_target.0, place_target.1, place_target.2),
            AIR
        );

        assert_eq!(core.select_block(DIRT)?, RESULT_SELECT);
        assert_eq!(core.selected_block, DIRT);

        let before_broken_count = core.inventory.count(broken_block);
        assert_eq!(core.break_block_world(break_target)?, RESULT_BREAK);
        assert_eq!(
            core.block_at_world(break_target.0, break_target.1, break_target.2),
            AIR
        );
        assert_eq!(core.inventory.count(broken_block), before_broken_count);
        assert_eq!(core.active_drop_count(), 1);

        core.tick_player_position_world(break_target)?;
        assert_eq!(core.inventory.count(broken_block), before_broken_count + 1);
        assert_eq!(core.active_drop_count(), 0);

        let before_dirt = core.inventory.count(DIRT);
        assert_eq!(core.place_block_world(break_target)?, RESULT_PLACE);
        assert_eq!(
            core.block_at_world(break_target.0, break_target.1, break_target.2),
            DIRT
        );
        assert_eq!(core.inventory.count(DIRT), before_dirt - 1);

        assert_eq!(core.place_block_world(place_target)?, RESULT_PLACE);
        assert_eq!(
            core.block_at_world(place_target.0, place_target.1, place_target.2),
            DIRT
        );

        let side_target = find_side_place_target(&core, place_target)
            .expect("expected a horizontal air cell next to tower top");
        let before_side_dirt = core.inventory.count(DIRT);
        assert_eq!(core.place_block_world(side_target)?, RESULT_PLACE);
        assert_eq!(
            core.block_at_world(side_target.0, side_target.1, side_target.2),
            DIRT
        );
        assert_eq!(core.inventory.count(DIRT), before_side_dirt - 1);

        let right_edge_x = (WORLD_BLOCK_WIDTH - WIDTH / 2 - 1) as i32;
        let center_y = (WORLD_BLOCK_HEIGHT / 2) as i32;
        core.ensure_chunk_window((right_edge_x / WIDTH as i32, center_y / WIDTH as i32), 1)?;
        assert_eq!(core.last_result, RESULT_LOAD_CHUNK);

        assert_eq!(core.quit()?, RESULT_QUIT);
        assert!(!core.running);

        Ok(())
    }
}
