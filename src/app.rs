use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use pixels::{Pixels, SurfaceTexture};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowAttributes, WindowId};

use crate::game_core::BraincraftCore;
use crate::protocol::{
    AIR, DAY_PHASE_DAWN, DAY_PHASE_DAY, DAY_PHASE_DUSK, DAY_PHASE_NIGHT, DEPTH, DIRT, GRASS,
    HEIGHT, MOB_DIR_EAST, MOB_DIR_NORTH, MOB_DIR_SOUTH, MOB_DIR_WEST, MOVE_INTENT_EAST,
    MOVE_INTENT_NONE, MOVE_INTENT_NORTH, MOVE_INTENT_SOUTH, MOVE_INTENT_WEST, PLACEABLE_BLOCKS,
    RENDER_MODE_BRAINFUCK, RENDER_MODE_RUST, RESULT_ATTACK, RESULT_ATTACK_KILL, WIDTH, block_glyph,
    world_to_chunk,
};
use crate::render::{Camera, RaycastHit, SoftwareRenderer, draw_shadowed_text, raycast};

pub const WINDOW_WIDTH: u32 = 960;
pub const WINDOW_HEIGHT: u32 = 540;
pub const RENDER_WIDTH: u32 = 480;
pub const RENDER_HEIGHT: u32 = 270;

const MOUSE_SENSITIVITY: f32 = 0.0024;
const CAMERA_EYE_HEIGHT: f32 = 1.08;
const CAMERA_PITCH_LIMIT: f32 = 1.565;
const CAMERA_FOLLOW_RATE: f32 = 14.0;
const CAMERA_VERTICAL_FOLLOW_RATE: f32 = 18.0;
const CAMERA_SNAP_DISTANCE_SQ: f32 = 9.0;
const STREAM_RADIUS: i32 = 1;
const LOOKAHEAD_CHUNK_RADIUS: i32 = 0;
const LOOKAHEAD_DISTANCE_BLOCKS: f32 = 24.0;
const MOB_HIT_FLASH_SECONDS: f32 = 0.15;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RendererMode {
    Rust3d,
    BrainfuckSurface,
}

impl RendererMode {
    fn label(self) -> &'static str {
        match self {
            Self::Rust3d => "Rust 3D",
            Self::BrainfuckSurface => "Brainfuck Surface",
        }
    }

    fn protocol_value(self) -> u8 {
        match self {
            Self::Rust3d => RENDER_MODE_RUST,
            Self::BrainfuckSurface => RENDER_MODE_BRAINFUCK,
        }
    }
}

#[derive(Default)]
struct InputState {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
    jump: bool,
    sprint: bool,
}

struct RuntimeState {
    core: BraincraftCore,
    renderer: SoftwareRenderer,
    camera: Camera,
    target: Option<RaycastHit>,
    input: InputState,
    mouse_delta: (f64, f64),
    last_frame: Instant,
    fps: f32,
    loaded_chunk_center: (i32, i32),
    lookahead_chunk_center: (i32, i32),
    renderer_mode: RendererMode,
    last_brainfuck_frame_cell: (i32, i32, i32),
    attack_queued: bool,
    pending_break_target: Option<(i32, i32, i32)>,
    pending_attack_cell: Option<(i32, i32, i32)>,
    mob_flash_cell: Option<(i32, i32, i32)>,
    mob_flash_timer: f32,
}

impl RuntimeState {
    fn load(game_path: &Path) -> Result<Self> {
        let core = BraincraftCore::load(game_path)?;
        let loaded_chunk_center = core.current_chunk_coords();
        let renderer = SoftwareRenderer::new(RENDER_WIDTH as usize, RENDER_HEIGHT as usize, 72.0)?;
        let camera = spawn_camera(&core);
        let lookahead_chunk_center = lookahead_chunk_for_camera(&camera);
        let last_brainfuck_frame_cell = core.player_cell_world();
        Ok(Self {
            core,
            renderer,
            camera,
            target: None,
            input: InputState::default(),
            mouse_delta: (0.0, 0.0),
            last_frame: Instant::now(),
            fps: 0.0,
            loaded_chunk_center,
            lookahead_chunk_center,
            renderer_mode: RendererMode::Rust3d,
            last_brainfuck_frame_cell,
            attack_queued: false,
            pending_break_target: None,
            pending_attack_cell: None,
            mob_flash_cell: None,
            mob_flash_timer: 0.0,
        })
    }

    fn cycle_selection(&mut self, delta: i32) -> Result<()> {
        let current = if PLACEABLE_BLOCKS.contains(&self.core.selected_block) {
            self.core.selected_block
        } else {
            GRASS
        };
        let current_index = PLACEABLE_BLOCKS
            .iter()
            .position(|&block| block == current)
            .unwrap_or(0) as i32;
        let new_index = (current_index + delta).rem_euclid(PLACEABLE_BLOCKS.len() as i32) as usize;
        self.core.select_block(PLACEABLE_BLOCKS[new_index])?;
        Ok(())
    }

    fn handle_key(&mut self, key: KeyCode, pressed: bool) -> Result<bool> {
        match key {
            KeyCode::KeyW => self.input.forward = pressed,
            KeyCode::KeyS => self.input.back = pressed,
            KeyCode::KeyA => self.input.left = pressed,
            KeyCode::KeyD => self.input.right = pressed,
            KeyCode::Space => self.input.jump = pressed,
            KeyCode::ShiftLeft => self.input.sprint = pressed,
            KeyCode::KeyF if pressed => self.queue_attack(None),
            KeyCode::Tab if pressed => self.toggle_renderer_mode()?,
            KeyCode::Digit1 if pressed => self.select_hotbar_index(0)?,
            KeyCode::Digit2 if pressed => self.select_hotbar_index(1)?,
            KeyCode::Digit3 if pressed => self.select_hotbar_index(2)?,
            KeyCode::Digit4 if pressed => self.select_hotbar_index(3)?,
            KeyCode::Digit5 if pressed => self.select_hotbar_index(4)?,
            KeyCode::Digit6 if pressed => self.select_hotbar_index(5)?,
            KeyCode::Digit7 if pressed => self.select_hotbar_index(6)?,
            KeyCode::Escape if pressed => {
                self.core.quit()?;
                return Ok(true);
            }
            _ => {}
        }
        Ok(false)
    }

    fn select_hotbar_index(&mut self, index: usize) -> Result<()> {
        if let Some(&block_id) = PLACEABLE_BLOCKS.get(index) {
            self.core.select_block(block_id)?;
        }
        Ok(())
    }

    fn handle_mouse_button(&mut self, button: MouseButton) -> Result<()> {
        if self.renderer_mode == RendererMode::BrainfuckSurface {
            return Ok(());
        }
        match button {
            MouseButton::Left => self.queue_attack(self.target.map(|hit| hit.block)),
            MouseButton::Right => {
                if let Some(hit) = self.target {
                    if let Some(place) = hit.place {
                        self.core.place_block_world(place)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn add_mouse_motion(&mut self, delta_x: f64, delta_y: f64) {
        self.mouse_delta.0 += delta_x;
        self.mouse_delta.1 += delta_y;
    }

    fn toggle_renderer_mode(&mut self) -> Result<()> {
        let next_mode = match self.renderer_mode {
            RendererMode::Rust3d => RendererMode::BrainfuckSurface,
            RendererMode::BrainfuckSurface => RendererMode::Rust3d,
        };
        self.set_renderer_mode(next_mode)
    }

    fn set_renderer_mode(&mut self, mode: RendererMode) -> Result<()> {
        self.renderer_mode = mode;
        self.core.set_render_mode(mode.protocol_value())?;
        if mode == RendererMode::BrainfuckSurface {
            self.last_brainfuck_frame_cell = self.core.player_cell_world();
        }
        Ok(())
    }

    fn update(&mut self) -> Result<()> {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().min(0.05);
        self.last_frame = now;
        self.fps = if dt > 0.0 { 1.0 / dt } else { 0.0 };
        self.mob_flash_timer = (self.mob_flash_timer - dt).max(0.0);
        if self.mob_flash_timer <= f32::EPSILON {
            self.mob_flash_cell = None;
        }

        self.camera.yaw += self.mouse_delta.0 as f32 * MOUSE_SENSITIVITY;
        self.camera.pitch = clamp(
            self.camera.pitch - self.mouse_delta.1 as f32 * MOUSE_SENSITIVITY,
            -CAMERA_PITCH_LIMIT,
            CAMERA_PITCH_LIMIT,
        );
        self.mouse_delta = (0.0, 0.0);
        let previous_player_cell = self.player_cell_world();

        if self.renderer_mode == RendererMode::BrainfuckSurface {
            self.core.request_brainfuck_frame();
        }

        self.core.set_input_state(
            self.input.forward,
            self.input.back,
            self.input.left,
            self.input.right,
            self.input.jump,
            self.input.sprint,
            self.attack_queued,
            quantize_view_dir(self.camera.yaw),
            move_intent_for_inputs(&self.input, self.camera.yaw),
        );
        self.core.tick_inputs()?;
        self.attack_queued = false;
        self.resolve_pending_attack()?;
        self.prevent_invalid_step_up(previous_player_cell)?;
        self.sync_camera_to_player(dt);

        let player_chunk = self.player_chunk();
        let lookahead_chunk = self.lookahead_chunk();
        let player_chunk_changed = player_chunk != self.loaded_chunk_center;
        let lookahead_chunk_changed = lookahead_chunk != self.lookahead_chunk_center;
        if player_chunk_changed {
            self.loaded_chunk_center = player_chunk;
        }
        if lookahead_chunk_changed {
            self.lookahead_chunk_center = lookahead_chunk;
        }
        let player_cell = self.player_cell_world();
        if player_chunk_changed {
            let _ = self
                .core
                .preload_chunk_window_step(player_chunk, STREAM_RADIUS)?;
        }
        if lookahead_chunk_changed && lookahead_chunk != player_chunk {
            let _ = self
                .core
                .preload_chunk_window_step(lookahead_chunk, LOOKAHEAD_CHUNK_RADIUS)?;
        }
        if self.renderer_mode == RendererMode::BrainfuckSurface {
            self.last_brainfuck_frame_cell = player_cell;
        }
        self.target = raycast(
            &self.core,
            self.camera.position(),
            self.camera.forward(),
            24.0,
        );
        Ok(())
    }

    fn render(&mut self, pixels: &mut Pixels<'_>) {
        let frame = pixels.frame_mut();
        match self.renderer_mode {
            RendererMode::Rust3d => self.renderer.render(
                frame,
                &self.core,
                &self.camera,
                self.target.as_ref(),
                self.mob_flash_cell,
            ),
            RendererMode::BrainfuckSurface => self
                .renderer
                .render_brainfuck_framebuffer(frame, &self.core),
        }
        self.draw_hud(frame);
    }

    fn draw_hud(&self, frame: &mut [u8]) {
        let (frame_width, _) = self.renderer.dimensions();
        let inventory = self.core.inventory;
        let day_label = match self.core.day_phase {
            DAY_PHASE_DAY => "Day",
            DAY_PHASE_DUSK => "Dusk",
            DAY_PHASE_NIGHT => "Night",
            DAY_PHASE_DAWN => "Dawn",
            _ => "Unknown",
        };
        let inventory_top = PLACEABLE_BLOCKS[..4]
            .iter()
            .map(|&block_id| format!("{}:{}", block_glyph(block_id), inventory.count(block_id)))
            .collect::<Vec<_>>()
            .join(" ");
        let inventory_bottom = PLACEABLE_BLOCKS[4..]
            .iter()
            .map(|&block_id| format!("{}:{}", block_glyph(block_id), inventory.count(block_id)))
            .collect::<Vec<_>>()
            .join(" ");
        let player_chunk = self.player_chunk();
        let target_text = if self.renderer_mode == RendererMode::BrainfuckSurface {
            "Target: BF render mode disables click targeting".to_string()
        } else if let Some(hit) = self.target {
            format!(
                "Target: ({}, {}, {})  face:{:?}  dist:{:.1}",
                hit.block.0, hit.block.1, hit.block.2, hit.normal, hit.distance
            )
        } else {
            "Target: none".to_string()
        };

        let lines = [
            format!("Render: {}  Tab toggle", self.renderer_mode.label()),
            format!("Selected: {}", self.core.selection_name()),
            format!(
                "Chunk: ({}, {})  Time: {}",
                player_chunk.0, player_chunk.1, day_label
            ),
            format!("Inv {}", inventory_top),
            format!("Inv {}", inventory_bottom),
            format!(
                "Drops: {}  Mobs: {}",
                self.core.active_drop_count(),
                self.core.active_mob_count()
            ),
            target_text,
            "WASD move  Space jump  Mouse look".to_string(),
            "LMB attack/break  RMB place  F attack  Wheel or 1-7 select".to_string(),
            "Shift sprint  Esc quit".to_string(),
            format!("{:.0} fps", self.fps),
        ];

        let mut y = 12;
        for line in lines {
            draw_shadowed_text(
                frame,
                frame_width,
                RENDER_HEIGHT as usize,
                8,
                y,
                1,
                &line,
                [245, 245, 245, 255],
            );
            y += 12;
        }
    }

    fn sync_camera_to_player(&mut self, dt: f32) {
        let (player_x, player_y, player_z) = self.core.player_world_position();
        let target_x = player_x;
        let target_y = player_y;
        let target_z = (player_z + CAMERA_EYE_HEIGHT).clamp(0.35, DEPTH as f32 - 0.35);
        let dx = target_x - self.camera.x;
        let dy = target_y - self.camera.y;
        let dz = target_z - self.camera.z;

        if dx * dx + dy * dy + dz * dz > CAMERA_SNAP_DISTANCE_SQ {
            self.camera.x = target_x;
            self.camera.y = target_y;
            self.camera.z = target_z;
            return;
        }

        let horizontal_blend = clamp(dt * CAMERA_FOLLOW_RATE, 0.0, 1.0);
        let vertical_blend = clamp(dt * CAMERA_VERTICAL_FOLLOW_RATE, 0.0, 1.0);
        self.camera.x += dx * horizontal_blend;
        self.camera.y += dy * horizontal_blend;
        self.camera.z += dz * vertical_blend;
    }

    fn player_chunk(&self) -> (i32, i32) {
        let (x, y, _) = self.player_cell_world();
        world_to_chunk(x, y)
            .map(|(chunk_x, chunk_y, _, _)| (chunk_x, chunk_y))
            .unwrap_or((0, 0))
    }

    fn lookahead_chunk(&self) -> (i32, i32) {
        lookahead_chunk_for_camera(&self.camera)
    }

    fn player_cell_world(&self) -> (i32, i32, i32) {
        self.core.player_cell_world()
    }

    fn queue_attack(&mut self, break_target: Option<(i32, i32, i32)>) {
        self.pending_attack_cell = Some(player_attack_cell(
            self.player_cell_world(),
            quantize_view_dir(self.camera.yaw),
        ));
        self.pending_break_target = break_target;
        self.attack_queued = true;
    }

    fn resolve_pending_attack(&mut self) -> Result<()> {
        let Some(attack_cell) = self.pending_attack_cell.take() else {
            self.pending_break_target = None;
            return Ok(());
        };
        if matches!(self.core.last_result, RESULT_ATTACK | RESULT_ATTACK_KILL) {
            self.mob_flash_cell = Some(attack_cell);
            self.mob_flash_timer = MOB_HIT_FLASH_SECONDS;
            self.pending_break_target = None;
            return Ok(());
        }
        if let Some(block) = self.pending_break_target.take() {
            self.core.break_block_world(block)?;
        }
        Ok(())
    }

    fn prevent_invalid_step_up(&mut self, previous_player_cell: (i32, i32, i32)) -> Result<()> {
        let current_player_cell = self.player_cell_world();
        if (current_player_cell.0 != previous_player_cell.0
            || current_player_cell.1 != previous_player_cell.1)
            && current_player_cell.2 > previous_player_cell.2 + 1
        {
            self.core.tick_player_position_world(previous_player_cell)?;
        }
        Ok(())
    }
}

pub fn run(game_path: PathBuf) -> Result<()> {
    let event_loop = EventLoop::new().context("failed to create winit event loop")?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = RuntimeApp::new(game_path);
    event_loop
        .run_app(&mut app)
        .context("winit event loop terminated with an error")?;

    if let Some(error) = app.fatal_error {
        return Err(anyhow!(error));
    }

    Ok(())
}

pub fn run_headless_smoke(game_path: &Path) -> Result<()> {
    let mut state = RuntimeState::load(game_path)?;
    if let Some((break_target, _place_target)) = find_surface_target(&state.core) {
        state.core.select_block(DIRT)?;
        state.core.break_block_world(break_target)?;
        state.core.tick_player_position_world(break_target)?;
        state.core.place_block_world(break_target)?;
    }
    state.set_renderer_mode(RendererMode::BrainfuckSurface)?;
    state.update()?;

    let mut frame = vec![0u8; (RENDER_WIDTH * RENDER_HEIGHT * 4) as usize];
    state.renderer.render(
        &mut frame,
        &state.core,
        &state.camera,
        state.target.as_ref(),
        None,
    );
    state.draw_hud(&mut frame);

    if !frame
        .chunks_exact(4)
        .any(|pixel| pixel[0] != 113 || pixel[1] != 186 || pixel[2] != 255)
    {
        return Err(anyhow!("headless smoke render produced only sky pixels"));
    }

    println!("headless smoke ok");
    Ok(())
}

struct RuntimeApp {
    game_path: PathBuf,
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    state: Option<RuntimeState>,
    fatal_error: Option<String>,
    cursor_captured: bool,
    window_focused: bool,
}

impl RuntimeApp {
    fn new(game_path: PathBuf) -> Self {
        Self {
            game_path,
            window: None,
            pixels: None,
            state: None,
            fatal_error: None,
            cursor_captured: false,
            window_focused: false,
        }
    }

    fn fail(&mut self, error: anyhow::Error, event_loop: &ActiveEventLoop) {
        self.fatal_error = Some(format!("{error:#}"));
        event_loop.exit();
    }

    fn request_quit(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(state) = self.state.as_mut() {
            let _ = state.core.quit();
        }
        event_loop.exit();
    }

    fn apply_cursor_capture(&mut self, capture: bool) {
        let Some(window) = self.window.as_ref() else {
            self.cursor_captured = capture;
            return;
        };
        if capture {
            window.set_cursor_visible(false);
            if let Err(error) = window.set_cursor_grab(CursorGrabMode::Locked) {
                let _ = window.set_cursor_grab(CursorGrabMode::Confined);
                eprintln!("cursor lock fallback: {error}");
            }
        } else {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            window.set_cursor_visible(true);
        }
        self.cursor_captured = capture;
    }

    fn create_window(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        if self.window.is_some() {
            return Ok(());
        }

        let attributes = WindowAttributes::default()
            .with_title("Braincraft")
            .with_inner_size(LogicalSize::new(WINDOW_WIDTH as f64, WINDOW_HEIGHT as f64))
            .with_min_inner_size(LogicalSize::new(640.0, 360.0));
        let window = Arc::new(event_loop.create_window(attributes)?);

        let surface_texture = SurfaceTexture::new(WINDOW_WIDTH, WINDOW_HEIGHT, window.clone());
        let pixels = Pixels::new(RENDER_WIDTH, RENDER_HEIGHT, surface_texture)?;

        let state = RuntimeState::load(&self.game_path)?;
        self.window = Some(window);
        self.pixels = Some(pixels);
        self.state = Some(state);
        self.window_focused = true;
        self.apply_cursor_capture(true);
        Ok(())
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let Some(pixels) = self.pixels.as_mut() else {
            return;
        };

        if let Err(error) = state.update() {
            self.fail(error, event_loop);
            return;
        }
        state.render(pixels);
        window.pre_present_notify();
        if let Err(error) = pixels.render() {
            self.fail(anyhow!("failed to present frame: {error}"), event_loop);
            return;
        }

        if !state.core.running {
            event_loop.exit();
        }
    }
}

impl ApplicationHandler for RuntimeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Err(error) = self.create_window(event_loop) {
            self.fail(error, event_loop);
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        if !self.cursor_captured || !self.window_focused {
            return;
        }
        if let DeviceEvent::MouseMotion { delta } = event {
            if let Some(state) = self.state.as_mut() {
                state.add_mouse_motion(delta.0, delta.1);
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.window.as_ref().map(Arc::as_ref).map(Window::id) != Some(window_id) {
            return;
        }

        match event {
            WindowEvent::CloseRequested => self.request_quit(event_loop),
            WindowEvent::Focused(focused) => {
                self.window_focused = focused;
                self.apply_cursor_capture(focused);
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            WindowEvent::Resized(size) => {
                if let Some(pixels) = self.pixels.as_mut() {
                    if let Err(error) = pixels.resize_surface(size.width, size.height) {
                        self.fail(anyhow!("failed to resize surface: {error}"), event_loop);
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(state) = self.state.as_mut() {
                    if let PhysicalKey::Code(code) = event.physical_key {
                        match state.handle_key(code, event.state == ElementState::Pressed) {
                            Ok(true) => self.request_quit(event_loop),
                            Ok(false) => {}
                            Err(error) => self.fail(error, event_loop),
                        }
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(state) = self.state.as_mut() {
                    let direction = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y.signum() as i32,
                        MouseScrollDelta::PixelDelta(position) => position.y.signum() as i32,
                    };
                    if direction != 0 {
                        if let Err(error) = state.cycle_selection(direction) {
                            self.fail(error, event_loop);
                        }
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => {
                if !self.cursor_captured {
                    self.apply_cursor_capture(true);
                    return;
                }
                if let Some(state) = self.state.as_mut() {
                    if let Err(error) = state.handle_mouse_button(button) {
                        self.fail(error, event_loop);
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

fn spawn_camera(core: &BraincraftCore) -> Camera {
    let (spawn_x, spawn_y, spawn_z) = core.player_world_position();
    Camera {
        x: spawn_x,
        y: spawn_y,
        z: (spawn_z + CAMERA_EYE_HEIGHT).min(DEPTH as f32 - 0.35),
        yaw: 0.75,
        pitch: -0.28,
    }
}

fn player_attack_cell(player_cell: (i32, i32, i32), view_dir: u8) -> (i32, i32, i32) {
    let mut target = player_cell;
    match view_dir {
        MOB_DIR_EAST => target.0 += 1,
        MOB_DIR_SOUTH => target.1 += 1,
        MOB_DIR_WEST => target.0 -= 1,
        _ => target.1 -= 1,
    }
    target
}

fn quantize_view_dir(yaw: f32) -> u8 {
    let tau = std::f32::consts::TAU;
    let normalized = yaw.rem_euclid(tau);
    let quarter_turn = tau / 4.0;
    let shifted = (normalized + quarter_turn / 2.0).rem_euclid(tau);
    match (shifted / quarter_turn).floor() as i32 {
        0 => MOB_DIR_EAST,
        1 => MOB_DIR_SOUTH,
        2 => MOB_DIR_WEST,
        _ => MOB_DIR_NORTH,
    }
}

fn move_intent_for_inputs(input: &InputState, yaw: f32) -> u8 {
    let mut dx = 0.0f32;
    let mut dy = 0.0f32;
    let forward_x = yaw.cos();
    let forward_y = yaw.sin();
    let right_x = -forward_y;
    let right_y = forward_x;

    if input.forward {
        dx += forward_x;
        dy += forward_y;
    }
    if input.back {
        dx -= forward_x;
        dy -= forward_y;
    }
    if input.right {
        dx += right_x;
        dy += right_y;
    }
    if input.left {
        dx -= right_x;
        dy -= right_y;
    }

    if dx.abs() < 0.001 && dy.abs() < 0.001 {
        return MOVE_INTENT_NONE;
    }
    if dx.abs() >= dy.abs() {
        if dx >= 0.0 {
            MOVE_INTENT_EAST
        } else {
            MOVE_INTENT_WEST
        }
    } else if dy >= 0.0 {
        MOVE_INTENT_SOUTH
    } else {
        MOVE_INTENT_NORTH
    }
}

fn clamp(value: f32, low: f32, high: f32) -> f32 {
    value.max(low).min(high)
}

fn find_surface_target(core: &BraincraftCore) -> Option<((i32, i32, i32), (i32, i32, i32))> {
    let (origin_x, origin_y) = core.current_chunk_origin();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let world_x = origin_x + x as i32;
            let world_y = origin_y + y as i32;
            let z = core.highest_solid_z_world(world_x, world_y);
            if z >= DEPTH - 1 {
                continue;
            }
            if core.block_at_usize(x, y, z) != AIR
                && core.block_at_usize(x, y, z + 1) == AIR
                && (z == 0 || core.block_at_usize(x, y, z - 1) != AIR)
            {
                return Some((
                    (world_x, world_y, z as i32),
                    (world_x, world_y, z as i32 + 1),
                ));
            }
        }
    }
    None
}

fn lookahead_chunk_for_camera(camera: &Camera) -> (i32, i32) {
    let world_x = (camera.x + camera.yaw.cos() * LOOKAHEAD_DISTANCE_BLOCKS).floor() as i32;
    let world_y = (camera.y + camera.yaw.sin() * LOOKAHEAD_DISTANCE_BLOCKS).floor() as i32;
    world_to_chunk(world_x, world_y)
        .map(|(chunk_x, chunk_y, _, _)| (chunk_x, chunk_y))
        .unwrap_or((0, 0))
}
