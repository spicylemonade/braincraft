use std::cmp::Ordering;
use std::path::PathBuf;

use anyhow::{Context, Result};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use image::imageops::FilterType;

use crate::game_core::BraincraftCore;
use crate::protocol::{
    DAY_SKY_COLORS, FACE_BOTTOM, FACE_SIDE, FACE_TOP, FRAME_HEIGHT, FRAME_WIDTH, FRAMEBUFFER_SIZE,
    FRAMEBUFFER_STRIDE, MATERIAL_COUNT, MATERIAL_GRASS_TOP, MATERIAL_LEAVES, MOB_ANIM_BOB,
    MOB_ANIM_LEG_A, MOB_ANIM_LEG_B, MOB_MODEL_SCALE, TEXTURE_PACK_DIR, texture_filename,
    world_in_bounds,
};

pub const SKY_COLOR: [u8; 4] = [113, 186, 255, 255];
pub const GROUND_COLOR: [u8; 4] = [70, 74, 80, 255];
const OUTLINE_COLOR: [u8; 4] = [18, 18, 18, 255];
const HIGHLIGHT_COLOR: [u8; 4] = [255, 242, 0, 255];
const CROSSHAIR_COLOR: [u8; 4] = [245, 245, 245, 255];
const UVS: [(f32, f32); 4] = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)];
const VISIBLE_CHUNK_RADIUS: i32 = 1;

type Vec3 = (f32, f32, f32);

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Camera {
    pub fn position(&self) -> Vec3 {
        (self.x, self.y, self.z)
    }

    pub fn forward(&self) -> Vec3 {
        let cos_pitch = self.pitch.cos();
        (
            cos_pitch * self.yaw.cos(),
            cos_pitch * self.yaw.sin(),
            self.pitch.sin(),
        )
    }

    pub fn right(&self) -> Vec3 {
        (-self.yaw.sin(), self.yaw.cos(), 0.0)
    }

    pub fn up(&self) -> Vec3 {
        normalize(cross(self.forward(), self.right()))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RaycastHit {
    pub block: (i32, i32, i32),
    pub place: Option<(i32, i32, i32)>,
    pub normal: (i32, i32, i32),
    pub distance: f32,
}

#[derive(Clone, Copy)]
struct FaceData {
    normal: (i32, i32, i32),
    vertices: [(f32, f32, f32); 4],
    face_kind: usize,
    light: f32,
}

const FACE_DATA: [FaceData; 6] = [
    FaceData {
        normal: (1, 0, 0),
        vertices: [
            (1.0, 0.0, 0.0),
            (1.0, 1.0, 0.0),
            (1.0, 1.0, 1.0),
            (1.0, 0.0, 1.0),
        ],
        face_kind: FACE_SIDE,
        light: 0.92,
    },
    FaceData {
        normal: (-1, 0, 0),
        vertices: [
            (0.0, 1.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 1.0),
            (0.0, 1.0, 1.0),
        ],
        face_kind: FACE_SIDE,
        light: 0.72,
    },
    FaceData {
        normal: (0, 1, 0),
        vertices: [
            (0.0, 1.0, 0.0),
            (1.0, 1.0, 0.0),
            (1.0, 1.0, 1.0),
            (0.0, 1.0, 1.0),
        ],
        face_kind: FACE_SIDE,
        light: 0.86,
    },
    FaceData {
        normal: (0, -1, 0),
        vertices: [
            (1.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 1.0),
            (1.0, 0.0, 1.0),
        ],
        face_kind: FACE_SIDE,
        light: 0.66,
    },
    FaceData {
        normal: (0, 0, 1),
        vertices: [
            (0.0, 0.0, 1.0),
            (1.0, 0.0, 1.0),
            (1.0, 1.0, 1.0),
            (0.0, 1.0, 1.0),
        ],
        face_kind: FACE_TOP,
        light: 1.12,
    },
    FaceData {
        normal: (0, 0, -1),
        vertices: [
            (0.0, 1.0, 0.0),
            (1.0, 1.0, 0.0),
            (1.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
        ],
        face_kind: FACE_BOTTOM,
        light: 0.50,
    },
];

const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

#[derive(Clone, Copy)]
enum FaceFill {
    Textured(u8),
    Flat([u8; 4]),
}

#[derive(Clone, Copy)]
struct FaceProjection {
    depth: f32,
    fill: FaceFill,
    light: f32,
    points: [(f32, f32); 4],
}

struct TextureAtlas {
    tile_size: usize,
    atlas_width: usize,
    atlas_pixels: Vec<u8>,
}

impl TextureAtlas {
    fn load_default() -> Result<Self> {
        let assets_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/textures");
        let pack_root = assets_root.join(TEXTURE_PACK_DIR);
        let root = if pack_root.is_dir() {
            pack_root
        } else {
            assets_root
        };
        let tile_size = 16usize;
        let atlas_width = tile_size * MATERIAL_COUNT;
        let mut atlas_pixels = vec![0u8; atlas_width * tile_size * 4];

        for material_id in 0..MATERIAL_COUNT {
            let path = root.join(texture_filename(material_id as u8));
            let image = image::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?
                .into_rgba8();
            let resized = image::imageops::resize(
                &image,
                tile_size as u32,
                tile_size as u32,
                FilterType::Nearest,
            );
            for y in 0..tile_size {
                for x in 0..tile_size {
                    let pixel = resized.get_pixel(x as u32, y as u32);
                    let atlas_x = material_id * tile_size + x;
                    let offset = (y * atlas_width + atlas_x) * 4;
                    atlas_pixels[offset..offset + 4].copy_from_slice(&pixel.0);
                }
            }
        }

        Ok(Self {
            tile_size,
            atlas_width,
            atlas_pixels,
        })
    }

    fn sample(&self, material_id: u8, u: f32, v: f32) -> [u8; 4] {
        let tile_x = usize::from(material_id).min(MATERIAL_COUNT - 1) * self.tile_size;
        let local_x = (u.clamp(0.0, 0.999_9) * self.tile_size as f32) as usize;
        let local_y = (v.clamp(0.0, 0.999_9) * self.tile_size as f32) as usize;
        let offset = (local_y * self.atlas_width + tile_x + local_x) * 4;
        tint_material_sample(
            material_id,
            [
                self.atlas_pixels[offset],
                self.atlas_pixels[offset + 1],
                self.atlas_pixels[offset + 2],
                self.atlas_pixels[offset + 3],
            ],
        )
    }
}

struct FrameBuffer<'a> {
    pixels: &'a mut [u8],
    width: usize,
    height: usize,
}

impl<'a> FrameBuffer<'a> {
    fn new(pixels: &'a mut [u8], width: usize, height: usize) -> Self {
        Self {
            pixels,
            width,
            height,
        }
    }

    fn clear(&mut self, color: [u8; 4]) {
        for chunk in self.pixels.chunks_exact_mut(4) {
            chunk.copy_from_slice(&color);
        }
    }

    fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: [u8; 4]) {
        for row in 0..height {
            for col in 0..width {
                self.put_pixel(x + col, y + row, color);
            }
        }
    }

    fn put_pixel(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if color[3] == 0 || x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let offset = (y as usize * self.width + x as usize) * 4;
        self.pixels[offset..offset + 4].copy_from_slice(&color);
    }

    fn draw_line(&mut self, start: (f32, f32), end: (f32, f32), color: [u8; 4]) {
        let mut x0 = start.0.round() as i32;
        let mut y0 = start.1.round() as i32;
        let x1 = end.0.round() as i32;
        let y1 = end.1.round() as i32;

        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            self.put_pixel(x0, y0, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let double_error = error * 2;
            if double_error >= dy {
                error += dy;
                x0 += sx;
            }
            if double_error <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    fn fill_textured_triangle(
        &mut self,
        atlas: &TextureAtlas,
        material_id: u8,
        vertices: [((f32, f32), (f32, f32)); 3],
        light: f32,
        depth: f32,
    ) {
        let a = vertices[0].0;
        let b = vertices[1].0;
        let c = vertices[2].0;
        let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as i32;
        let max_x = a.0.max(b.0).max(c.0).ceil().min((self.width - 1) as f32) as i32;
        let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as i32;
        let max_y = a.1.max(b.1).max(c.1).ceil().min((self.height - 1) as f32) as i32;

        let area = edge(a, b, c);
        if area.abs() <= f32::EPSILON {
            return;
        }

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let point = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = edge(b, c, point) / area;
                let w1 = edge(c, a, point) / area;
                let w2 = edge(a, b, point) / area;
                if w0 >= -0.001 && w1 >= -0.001 && w2 >= -0.001 {
                    let u = vertices[0].1.0 * w0 + vertices[1].1.0 * w1 + vertices[2].1.0 * w2;
                    let v = vertices[0].1.1 * w0 + vertices[1].1.1 * w1 + vertices[2].1.1 * w2;
                    let color = shade_rgba(atlas.sample(material_id, u, v), light, depth);
                    self.put_pixel(x, y, color);
                }
            }
        }
    }

    fn fill_textured_quad(
        &mut self,
        atlas: &TextureAtlas,
        material_id: u8,
        points: &[(f32, f32); 4],
        light: f32,
        depth: f32,
    ) {
        self.fill_textured_triangle(
            atlas,
            material_id,
            [
                (points[0], UVS[0]),
                (points[1], UVS[1]),
                (points[2], UVS[2]),
            ],
            light,
            depth,
        );
        self.fill_textured_triangle(
            atlas,
            material_id,
            [
                (points[0], UVS[0]),
                (points[2], UVS[2]),
                (points[3], UVS[3]),
            ],
            light,
            depth,
        );
    }

    fn fill_flat_triangle(&mut self, points: [(f32, f32); 3], color: [u8; 4]) {
        let a = points[0];
        let b = points[1];
        let c = points[2];
        let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as i32;
        let max_x = a.0.max(b.0).max(c.0).ceil().min((self.width - 1) as f32) as i32;
        let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as i32;
        let max_y = a.1.max(b.1).max(c.1).ceil().min((self.height - 1) as f32) as i32;

        let area = edge(a, b, c);
        if area.abs() <= f32::EPSILON {
            return;
        }

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let point = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = edge(b, c, point) / area;
                let w1 = edge(c, a, point) / area;
                let w2 = edge(a, b, point) / area;
                if w0 >= -0.001 && w1 >= -0.001 && w2 >= -0.001 {
                    self.put_pixel(x, y, color);
                }
            }
        }
    }

    fn fill_flat_quad(&mut self, points: &[(f32, f32); 4], color: [u8; 4]) {
        self.fill_flat_triangle([points[0], points[1], points[2]], color);
        self.fill_flat_triangle([points[0], points[2], points[3]], color);
    }

    fn outline_quad(&mut self, points: &[(f32, f32); 4], color: [u8; 4]) {
        for index in 0..4 {
            let next = (index + 1) % 4;
            self.draw_line(points[index], points[next], color);
        }
    }
}

pub struct SoftwareRenderer {
    width: usize,
    height: usize,
    focal_length: f32,
    atlas: TextureAtlas,
}

impl SoftwareRenderer {
    pub fn new(width: usize, height: usize, fov_degrees: f32) -> Result<Self> {
        let focal_length = width as f32 / (2.0 * (fov_degrees.to_radians() / 2.0).tan());
        Ok(Self {
            width,
            height,
            focal_length,
            atlas: TextureAtlas::load_default()?,
        })
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    pub fn render_brainfuck_framebuffer(&self, frame: &mut [u8], core: &BraincraftCore) {
        let mut buffer = FrameBuffer::new(frame, self.width, self.height);
        buffer.clear([20, 20, 24, 255]);

        if core.framebuffer.len() < FRAMEBUFFER_SIZE {
            return;
        }

        let scale = (self.width / FRAME_WIDTH)
            .min(self.height / FRAME_HEIGHT)
            .max(1);
        let draw_width = FRAME_WIDTH * scale;
        let draw_height = FRAME_HEIGHT * scale;
        let offset_x = ((self.width - draw_width) / 2) as i32;
        let offset_y = ((self.height - draw_height) / 2) as i32;

        for src_y in 0..FRAME_HEIGHT {
            for src_x in 0..FRAME_WIDTH {
                let src_offset = (src_y * FRAME_WIDTH + src_x) * FRAMEBUFFER_STRIDE;
                let color = [
                    core.framebuffer[src_offset],
                    core.framebuffer[src_offset + 1],
                    core.framebuffer[src_offset + 2],
                    255,
                ];
                buffer.fill_rect(
                    offset_x + (src_x * scale) as i32,
                    offset_y + (src_y * scale) as i32,
                    scale as i32,
                    scale as i32,
                    color,
                );
            }
        }
    }

    pub fn render(
        &self,
        frame: &mut [u8],
        core: &BraincraftCore,
        camera: &Camera,
        target: Option<&RaycastHit>,
        flash_cell: Option<(i32, i32, i32)>,
    ) {
        let mut buffer = FrameBuffer::new(frame, self.width, self.height);
        let ambient = ambient_factor(core.ambient_level);
        buffer.clear(sky_rgba(core.day_phase));
        buffer.fill_rect(
            0,
            (self.height / 2) as i32,
            self.width as i32,
            (self.height / 2) as i32,
            ground_rgba(ambient),
        );

        let mut faces = Vec::new();
        core.for_each_solid_block_in_window(
            core.current_chunk_coords(),
            VISIBLE_CHUNK_RADIUS,
            |x, y, z, block| {
                for face in FACE_DATA {
                    let (nx, ny, nz) = face.normal;
                    if core.is_solid_world(x + nx, y + ny, z + nz) {
                        continue;
                    }

                    let face_center = (
                        x as f32 + 0.5 + nx as f32 * 0.5,
                        y as f32 + 0.5 + ny as f32 * 0.5,
                        z as f32 + 0.5 + nz as f32 * 0.5,
                    );
                    let to_face = subtract(face_center, camera.position());
                    let normal = (nx as f32, ny as f32, nz as f32);
                    if dot(normal, to_face) >= 0.0 {
                        continue;
                    }

                    let mut points = [(0.0, 0.0); 4];
                    let mut depths = [0.0; 4];
                    let mut projected_all = true;
                    for (index, (vx, vy, vz)) in face.vertices.iter().enumerate() {
                        let Some((screen_x, screen_y, depth)) = project_point(
                            (x as f32 + vx, y as f32 + vy, z as f32 + vz),
                            camera,
                            self.width,
                            self.height,
                            self.focal_length,
                        ) else {
                            projected_all = false;
                            break;
                        };
                        points[index] = (screen_x, screen_y);
                        depths[index] = depth;
                    }

                    if projected_all {
                        let average_depth = depths.iter().sum::<f32>() / depths.len() as f32;
                        faces.push(FaceProjection {
                            depth: average_depth,
                            fill: FaceFill::Textured(core.material_for_face(block, face.face_kind)),
                            light: face.light,
                            points,
                        });
                    }
                }
            },
        );

        self.append_mob_faces(&mut faces, core, camera, flash_cell);
        self.append_drop_faces(&mut faces, core, camera);

        faces.sort_by(|left, right| {
            right
                .depth
                .partial_cmp(&left.depth)
                .unwrap_or(Ordering::Equal)
        });

        for face in faces {
            match face.fill {
                FaceFill::Textured(material_id) => buffer.fill_textured_quad(
                    &self.atlas,
                    material_id,
                    &face.points,
                    face.light * ambient,
                    face.depth,
                ),
                FaceFill::Flat(color) => buffer.fill_flat_quad(
                    &face.points,
                    shade_rgba(color, face.light * ambient, face.depth),
                ),
            }
            buffer.outline_quad(&face.points, OUTLINE_COLOR);
        }

        if let Some(hit) = target {
            self.draw_highlight(&mut buffer, camera, hit.block);
        }

        self.draw_crosshair(&mut buffer);
    }

    fn draw_crosshair(&self, buffer: &mut FrameBuffer<'_>) {
        let center_x = (self.width / 2) as f32;
        let center_y = (self.height / 2) as f32;
        buffer.draw_line(
            (center_x - 6.0, center_y),
            (center_x + 6.0, center_y),
            CROSSHAIR_COLOR,
        );
        buffer.draw_line(
            (center_x, center_y - 6.0),
            (center_x, center_y + 6.0),
            CROSSHAIR_COLOR,
        );
    }

    fn append_drop_faces(
        &self,
        faces: &mut Vec<FaceProjection>,
        core: &BraincraftCore,
        camera: &Camera,
    ) {
        core.for_each_active_drop_in_window(
            core.current_chunk_coords(),
            VISIBLE_CHUNK_RADIUS,
            |coords, drop| {
                let (x, y, z) = drop.world_position(coords);
                let bob = ((drop.age as f32) / 6.0).sin() * 0.08;
                append_textured_cuboid_faces(
                    faces,
                    core,
                    camera,
                    self.width,
                    self.height,
                    self.focal_length,
                    drop.block_id,
                    (x as f32 + 0.24, y as f32 + 0.24, z as f32 + 0.12 + bob),
                    (x as f32 + 0.76, y as f32 + 0.76, z as f32 + 0.64 + bob),
                );
            },
        );
    }

    fn append_mob_faces(
        &self,
        faces: &mut Vec<FaceProjection>,
        core: &BraincraftCore,
        camera: &Camera,
        flash_cell: Option<(i32, i32, i32)>,
    ) {
        core.for_each_active_mob_in_window(
            core.current_chunk_coords(),
            VISIBLE_CHUNK_RADIUS,
            |coords, mob| {
                if !mob.active || mob.z == 0 {
                    return;
                }

                let (x, y, z) = mob.world_position(coords);
                let render_kind = core.mob_render_kind(mob.kind);
                let part_count = (render_kind.part_count as usize).min(render_kind.parts.len());
                if part_count == 0 {
                    return;
                }
                let gait_phase = mob.gait % 4;
                let body_bob = match gait_phase {
                    0 | 2 => 0.03,
                    _ => 0.0,
                };
                let lifted_pair_a = if gait_phase < 2 { 0.08 } else { 0.0 };
                let lifted_pair_b = if gait_phase >= 2 { 0.08 } else { 0.0 };

                let base_x = x as f32;
                let base_y = y as f32;
                let base_z = z as f32;

                for part_index in 0..part_count {
                    let part = render_kind.parts[part_index];
                    let palette = render_kind
                        .palettes
                        .get(part.palette_slot as usize)
                        .copied()
                        .unwrap_or([255, 0, 255]);
                    let color = if flash_cell == Some((x, y, z)) {
                        [255, 92, 92, 255]
                    } else {
                        [palette[0], palette[1], palette[2], 255]
                    };
                    let local_min = (
                        model_coord(part.min[0]),
                        model_coord(part.min[1]),
                        model_coord(part.min[2]),
                    );
                    let local_max = (
                        model_coord(part.max[0]),
                        model_coord(part.max[1]),
                        model_coord(part.max[2]),
                    );
                    let (rotated_min, rotated_max) =
                        rotate_local_bounds(local_min, local_max, mob.dir);
                    let z_offset = match part.anim_group {
                        MOB_ANIM_BOB => body_bob,
                        MOB_ANIM_LEG_A => lifted_pair_a,
                        MOB_ANIM_LEG_B => lifted_pair_b,
                        _ => 0.0,
                    };
                    append_cuboid_faces(
                        faces,
                        camera,
                        self.width,
                        self.height,
                        self.focal_length,
                        (
                            base_x + rotated_min.0,
                            base_y + rotated_min.1,
                            base_z + rotated_min.2 + z_offset,
                        ),
                        (
                            base_x + rotated_max.0,
                            base_y + rotated_max.1,
                            base_z + rotated_max.2 + z_offset,
                        ),
                        color,
                    );
                }
            },
        );
    }

    fn draw_highlight(
        &self,
        buffer: &mut FrameBuffer<'_>,
        camera: &Camera,
        block: (i32, i32, i32),
    ) {
        let (x, y, z) = block;
        let vertices = [
            (x as f32, y as f32, z as f32),
            (x as f32 + 1.0, y as f32, z as f32),
            (x as f32 + 1.0, y as f32 + 1.0, z as f32),
            (x as f32, y as f32 + 1.0, z as f32),
            (x as f32, y as f32, z as f32 + 1.0),
            (x as f32 + 1.0, y as f32, z as f32 + 1.0),
            (x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0),
            (x as f32, y as f32 + 1.0, z as f32 + 1.0),
        ];

        let mut projected = [(0.0, 0.0); 8];
        for (index, vertex) in vertices.iter().enumerate() {
            let Some((screen_x, screen_y, _)) =
                project_point(*vertex, camera, self.width, self.height, self.focal_length)
            else {
                return;
            };
            projected[index] = (screen_x, screen_y);
        }

        for (start, end) in CUBE_EDGES {
            buffer.draw_line(projected[start], projected[end], HIGHLIGHT_COLOR);
        }
    }
}

pub fn draw_shadowed_text(
    frame: &mut [u8],
    frame_width: usize,
    frame_height: usize,
    x: i32,
    y: i32,
    scale: i32,
    text: &str,
    color: [u8; 4],
) {
    draw_text(
        frame,
        frame_width,
        frame_height,
        x + 1,
        y + 1,
        scale,
        text,
        [20, 20, 20, 255],
    );
    draw_text(frame, frame_width, frame_height, x, y, scale, text, color);
}

pub fn draw_text(
    frame: &mut [u8],
    frame_width: usize,
    frame_height: usize,
    x: i32,
    y: i32,
    scale: i32,
    text: &str,
    color: [u8; 4],
) {
    let mut buffer = FrameBuffer::new(frame, frame_width, frame_height);
    let mut cursor_x = x;
    let mut cursor_y = y;

    for ch in text.chars() {
        if ch == '\n' {
            cursor_x = x;
            cursor_y += 8 * scale + scale;
            continue;
        }

        if let Some(glyph) = BASIC_FONTS.get(ch) {
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..8 {
                    if (bits >> col) & 1 == 1 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                buffer.put_pixel(
                                    cursor_x + col * scale + sx,
                                    cursor_y + row as i32 * scale + sy,
                                    color,
                                );
                            }
                        }
                    }
                }
            }
        }

        cursor_x += 8 * scale;
    }
}

pub fn raycast(
    core: &BraincraftCore,
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
) -> Option<RaycastHit> {
    let (dx, dy, dz) = normalize(direction);
    if dx == 0.0 && dy == 0.0 && dz == 0.0 {
        return None;
    }

    let mut x = origin.0.floor() as i32;
    let mut y = origin.1.floor() as i32;
    let mut z = origin.2.floor() as i32;

    let step_x = sign(dx);
    let step_y = sign(dy);
    let step_z = sign(dz);

    let (mut t_max_x, t_delta_x) = axis_distance(dx, origin.0, x, step_x);
    let (mut t_max_y, t_delta_y) = axis_distance(dy, origin.1, y, step_y);
    let (mut t_max_z, t_delta_z) = axis_distance(dz, origin.2, z, step_z);

    let mut distance = 0.0f32;

    while distance <= max_distance {
        let previous = (x, y, z);
        let normal = if t_max_x <= t_max_y && t_max_x <= t_max_z {
            x += step_x;
            distance = t_max_x;
            t_max_x += t_delta_x;
            (-step_x, 0, 0)
        } else if t_max_y <= t_max_z {
            y += step_y;
            distance = t_max_y;
            t_max_y += t_delta_y;
            (0, -step_y, 0)
        } else {
            z += step_z;
            distance = t_max_z;
            t_max_z += t_delta_z;
            (0, 0, -step_z)
        };

        if distance > max_distance {
            break;
        }

        if world_in_bounds(x, y, z) && core.is_solid_world(x, y, z) {
            let place = if world_in_bounds(previous.0, previous.1, previous.2)
                && !core.is_solid_world(previous.0, previous.1, previous.2)
            {
                Some(previous)
            } else {
                None
            };
            return Some(RaycastHit {
                block: (x, y, z),
                place,
                normal,
                distance,
            });
        }
    }

    None
}

pub fn normalize(vector: Vec3) -> Vec3 {
    let length = dot(vector, vector).sqrt();
    if length == 0.0 {
        (0.0, 0.0, 0.0)
    } else {
        (vector.0 / length, vector.1 / length, vector.2 / length)
    }
}

fn subtract(a: Vec3, b: Vec3) -> Vec3 {
    (a.0 - b.0, a.1 - b.1, a.2 - b.2)
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    (
        a.1 * b.2 - a.2 * b.1,
        a.2 * b.0 - a.0 * b.2,
        a.0 * b.1 - a.1 * b.0,
    )
}

fn sign(value: f32) -> i32 {
    if value > 0.0 {
        1
    } else if value < 0.0 {
        -1
    } else {
        0
    }
}

fn axis_distance(component: f32, origin: f32, cell: i32, step: i32) -> (f32, f32) {
    if component == 0.0 {
        return (f32::INFINITY, f32::INFINITY);
    }
    let next_boundary = if step > 0 {
        cell as f32 + 1.0
    } else {
        cell as f32
    };
    (
        (next_boundary - origin) / component,
        (1.0 / component).abs(),
    )
}

fn append_cuboid_faces(
    faces: &mut Vec<FaceProjection>,
    camera: &Camera,
    width: usize,
    height: usize,
    focal_length: f32,
    min: Vec3,
    max: Vec3,
    color: [u8; 4],
) {
    for face in FACE_DATA {
        let face_center = (
            if face.normal.0 >= 0 { max.0 } else { min.0 },
            if face.normal.1 >= 0 { max.1 } else { min.1 },
            if face.normal.2 >= 0 { max.2 } else { min.2 },
        );
        let to_face = subtract(face_center, camera.position());
        let normal = (
            face.normal.0 as f32,
            face.normal.1 as f32,
            face.normal.2 as f32,
        );
        if dot(normal, to_face) >= 0.0 {
            continue;
        }

        let mut points = [(0.0, 0.0); 4];
        let mut depths = [0.0; 4];
        let mut projected_all = true;
        for (index, (vx, vy, vz)) in face.vertices.iter().enumerate() {
            let Some((screen_x, screen_y, depth)) = project_point(
                (
                    lerp_axis(min.0, max.0, *vx),
                    lerp_axis(min.1, max.1, *vy),
                    lerp_axis(min.2, max.2, *vz),
                ),
                camera,
                width,
                height,
                focal_length,
            ) else {
                projected_all = false;
                break;
            };
            points[index] = (screen_x, screen_y);
            depths[index] = depth;
        }

        if projected_all {
            faces.push(FaceProjection {
                depth: depths.iter().sum::<f32>() / depths.len() as f32,
                fill: FaceFill::Flat(color),
                light: face.light,
                points,
            });
        }
    }
}

fn append_textured_cuboid_faces(
    faces: &mut Vec<FaceProjection>,
    core: &BraincraftCore,
    camera: &Camera,
    width: usize,
    height: usize,
    focal_length: f32,
    block_id: u8,
    min: Vec3,
    max: Vec3,
) {
    for face in FACE_DATA {
        let face_center = (
            if face.normal.0 >= 0 { max.0 } else { min.0 },
            if face.normal.1 >= 0 { max.1 } else { min.1 },
            if face.normal.2 >= 0 { max.2 } else { min.2 },
        );
        let to_face = subtract(face_center, camera.position());
        let normal = (
            face.normal.0 as f32,
            face.normal.1 as f32,
            face.normal.2 as f32,
        );
        if dot(normal, to_face) >= 0.0 {
            continue;
        }

        let mut points = [(0.0, 0.0); 4];
        let mut depths = [0.0; 4];
        let mut projected_all = true;
        for (index, (vx, vy, vz)) in face.vertices.iter().enumerate() {
            let Some((screen_x, screen_y, depth)) = project_point(
                (
                    lerp_axis(min.0, max.0, *vx),
                    lerp_axis(min.1, max.1, *vy),
                    lerp_axis(min.2, max.2, *vz),
                ),
                camera,
                width,
                height,
                focal_length,
            ) else {
                projected_all = false;
                break;
            };
            points[index] = (screen_x, screen_y);
            depths[index] = depth;
        }

        if projected_all {
            faces.push(FaceProjection {
                depth: depths.iter().sum::<f32>() / depths.len() as f32,
                fill: FaceFill::Textured(core.material_for_face(block_id, face.face_kind)),
                light: face.light,
                points,
            });
        }
    }
}

fn lerp_axis(min: f32, max: f32, factor: f32) -> f32 {
    min + (max - min) * factor
}

fn model_coord(raw: u8) -> f32 {
    raw as f32 / MOB_MODEL_SCALE
}

fn rotate_local_xy(x: f32, y: f32, dir: u8) -> (f32, f32) {
    match dir % 4 {
        0 => (x, y),
        1 => (1.0 - y, x),
        2 => (1.0 - x, 1.0 - y),
        _ => (y, 1.0 - x),
    }
}

fn rotate_local_bounds(min: Vec3, max: Vec3, dir: u8) -> (Vec3, Vec3) {
    let corners = [
        (min.0, min.1),
        (min.0, max.1),
        (max.0, min.1),
        (max.0, max.1),
    ];
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for (x, y) in corners {
        let (rotated_x, rotated_y) = rotate_local_xy(x, y, dir);
        min_x = min_x.min(rotated_x);
        min_y = min_y.min(rotated_y);
        max_x = max_x.max(rotated_x);
        max_y = max_y.max(rotated_y);
    }
    ((min_x, min_y, min.2), (max_x, max_y, max.2))
}

fn ambient_factor(level: u8) -> f32 {
    match level {
        0 => 0.34,
        1 => 0.52,
        2 => 0.74,
        _ => 1.0,
    }
}

fn scale_rgba(color: [u8; 4], factor: f32) -> [u8; 4] {
    [
        (color[0] as f32 * factor).clamp(0.0, 255.0) as u8,
        (color[1] as f32 * factor).clamp(0.0, 255.0) as u8,
        (color[2] as f32 * factor).clamp(0.0, 255.0) as u8,
        color[3],
    ]
}

fn tint_material_sample(material_id: u8, color: [u8; 4]) -> [u8; 4] {
    let tint = match material_id {
        MATERIAL_GRASS_TOP => Some((124u8, 189u8, 107u8)),
        MATERIAL_LEAVES => Some((92u8, 168u8, 78u8)),
        _ => None,
    };
    let Some((tr, tg, tb)) = tint else {
        return color;
    };

    [
        ((color[0] as u16 * tr as u16) / 255) as u8,
        ((color[1] as u16 * tg as u16) / 255) as u8,
        ((color[2] as u16 * tb as u16) / 255) as u8,
        color[3],
    ]
}

fn sky_rgba(phase: u8) -> [u8; 4] {
    let (r, g, b) = DAY_SKY_COLORS.get(phase as usize).copied().unwrap_or((
        SKY_COLOR[0],
        SKY_COLOR[1],
        SKY_COLOR[2],
    ));
    [r, g, b, 255]
}

fn ground_rgba(ambient: f32) -> [u8; 4] {
    scale_rgba(GROUND_COLOR, ambient.clamp(0.42, 1.0) * 0.9)
}

fn shade_rgba(color: [u8; 4], light: f32, depth: f32) -> [u8; 4] {
    let fog = (1.0 - depth / 48.0).max(0.42);
    let factor = light * fog;
    [
        (color[0] as f32 * factor).clamp(10.0, 255.0) as u8,
        (color[1] as f32 * factor).clamp(10.0, 255.0) as u8,
        (color[2] as f32 * factor).clamp(10.0, 255.0) as u8,
        color[3],
    ]
}

fn project_point(
    point: Vec3,
    camera: &Camera,
    width: usize,
    height: usize,
    focal_length: f32,
) -> Option<(f32, f32, f32)> {
    let relative = subtract(point, camera.position());
    let cam_x = dot(relative, camera.right());
    let cam_y = dot(relative, camera.up());
    let cam_z = dot(relative, camera.forward());
    if cam_z <= 0.08 {
        return None;
    }
    let screen_x = width as f32 * 0.5 + (cam_x / cam_z) * focal_length;
    let screen_y = height as f32 * 0.5 - (cam_y / cam_z) * focal_length;
    Some((screen_x, screen_y, cam_z))
}

fn edge(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    (p.0 - a.0) * (b.1 - a.1) - (p.1 - a.1) * (b.0 - a.0)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use anyhow::Result;

    use super::{Camera, SKY_COLOR, SoftwareRenderer, raycast};
    use crate::game_core::BraincraftCore;
    use crate::protocol::{WORLD_BLOCK_HEIGHT, WORLD_BLOCK_WIDTH};

    fn game_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("game.bf")
    }

    fn centered_camera(core: &BraincraftCore) -> Camera {
        let world_x = (WORLD_BLOCK_WIDTH / 2) as i32;
        let world_y = (WORLD_BLOCK_HEIGHT / 2) as i32;
        let surface_z = core.highest_solid_z_world(world_x, world_y);
        Camera {
            x: world_x as f32 + 0.5,
            y: world_y as f32 + 0.5,
            z: surface_z as f32 + 3.0,
            yaw: 0.75,
            pitch: -0.32,
        }
    }

    #[test]
    fn raycast_hits_visible_voxel() -> Result<()> {
        let mut core = BraincraftCore::load(&game_path())?;
        core.ensure_chunk_window(core.current_chunk_coords(), 1)?;
        let camera = centered_camera(&core);
        let hit = raycast(&core, camera.position(), camera.forward(), 24.0);
        assert!(hit.is_some());
        Ok(())
    }

    #[test]
    fn renderer_draws_world_geometry() -> Result<()> {
        let mut core = BraincraftCore::load(&game_path())?;
        core.ensure_chunk_window(core.current_chunk_coords(), 1)?;
        let renderer = SoftwareRenderer::new(160, 90, 72.0)?;
        let camera = centered_camera(&core);
        let mut frame = vec![0; 160 * 90 * 4];
        let target = raycast(&core, camera.position(), camera.forward(), 24.0);
        renderer.render(&mut frame, &core, &camera, target.as_ref(), None);
        assert!(
            frame
                .chunks_exact(4)
                .any(|pixel| pixel != SKY_COLOR.as_slice())
        );
        Ok(())
    }
}
