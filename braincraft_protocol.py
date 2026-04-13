from __future__ import annotations

import math

WIDTH = 16
HEIGHT = 16
DEPTH = 16
WORLD_SIZE = WIDTH * HEIGHT * DEPTH

WORLD_CHUNKS_X = 8
WORLD_CHUNKS_Y = 8
WORLD_BLOCK_WIDTH = WORLD_CHUNKS_X * WIDTH
WORLD_BLOCK_HEIGHT = WORLD_CHUNKS_Y * HEIGHT
SPAWN_CHUNK_X = WORLD_CHUNKS_X // 2
SPAWN_CHUNK_Y = WORLD_CHUNKS_Y // 2

AIR = 0
GRASS = 1
DIRT = 2
STONE = 3
SAND = 4
GRAVEL = 5
LOG = 6
LEAVES = 7

BLOCK_COUNT = 8
SOLID_BLOCKS = (GRASS, DIRT, STONE, SAND, GRAVEL, LOG, LEAVES)
PLACEABLE_BLOCKS = SOLID_BLOCKS

BLOCK_NAMES: dict[int, str] = {
    AIR: "Air",
    GRASS: "Grass",
    DIRT: "Dirt",
    STONE: "Stone",
    SAND: "Sand",
    GRAVEL: "Gravel",
    LOG: "Log",
    LEAVES: "Leaves",
}

BLOCK_GLYPHS: dict[int, str] = {
    AIR: ".",
    GRASS: "G",
    DIRT: "D",
    STONE: "S",
    SAND: "A",
    GRAVEL: "V",
    LOG: "L",
    LEAVES: "*",
}

BLOCK_COLORS: dict[int, tuple[int, int, int]] = {
    GRASS: (106, 168, 79),
    DIRT: (121, 85, 58),
    STONE: (124, 131, 138),
    SAND: (194, 178, 128),
    GRAVEL: (136, 126, 118),
    LOG: (102, 81, 49),
    LEAVES: (76, 134, 64),
}

MATERIAL_GRASS_TOP = 0
MATERIAL_GRASS_SIDE = 1
MATERIAL_DIRT = 2
MATERIAL_STONE = 3
MATERIAL_SAND = 4
MATERIAL_GRAVEL = 5
MATERIAL_LOG_SIDE = 6
MATERIAL_LOG_TOP = 7
MATERIAL_LEAVES = 8

MATERIAL_COUNT = 9
MATERIAL_NAMES: dict[int, str] = {
    MATERIAL_GRASS_TOP: "grass_top",
    MATERIAL_GRASS_SIDE: "grass_side",
    MATERIAL_DIRT: "dirt",
    MATERIAL_STONE: "stone",
    MATERIAL_SAND: "sand",
    MATERIAL_GRAVEL: "gravel",
    MATERIAL_LOG_SIDE: "log_side",
    MATERIAL_LOG_TOP: "log_top",
    MATERIAL_LEAVES: "leaves",
}

TEXTURE_PACK_DIR = "InventivetalentDev minecraft-assets 1.19.3 assets-minecraft_textures_block"
TEXTURE_FILENAMES: dict[int, str] = {
    MATERIAL_GRASS_TOP: "grass_block_top.png",
    MATERIAL_GRASS_SIDE: "grass_block_side.png",
    MATERIAL_DIRT: "dirt.png",
    MATERIAL_STONE: "stone.png",
    MATERIAL_SAND: "sand.png",
    MATERIAL_GRAVEL: "gravel.png",
    MATERIAL_LOG_SIDE: "oak_log.png",
    MATERIAL_LOG_TOP: "oak_log_top.png",
    MATERIAL_LEAVES: "oak_leaves.png",
}

FACE_TOP = 0
FACE_SIDE = 1
FACE_BOTTOM = 2
FACE_COUNT = 3

BLOCK_FACE_MATERIALS: dict[int, tuple[int, int, int]] = {
    AIR: (MATERIAL_DIRT, MATERIAL_DIRT, MATERIAL_DIRT),
    GRASS: (MATERIAL_GRASS_TOP, MATERIAL_GRASS_SIDE, MATERIAL_DIRT),
    DIRT: (MATERIAL_DIRT, MATERIAL_DIRT, MATERIAL_DIRT),
    STONE: (MATERIAL_STONE, MATERIAL_STONE, MATERIAL_STONE),
    SAND: (MATERIAL_SAND, MATERIAL_SAND, MATERIAL_SAND),
    GRAVEL: (MATERIAL_GRAVEL, MATERIAL_GRAVEL, MATERIAL_GRAVEL),
    LOG: (MATERIAL_LOG_TOP, MATERIAL_LOG_SIDE, MATERIAL_LOG_TOP),
    LEAVES: (MATERIAL_LEAVES, MATERIAL_LEAVES, MATERIAL_LEAVES),
}

ACTION_NONE = 0
ACTION_BREAK = 1
ACTION_PLACE = 2
ACTION_SELECT = 3
ACTION_QUIT = 4
ACTION_LOAD_CHUNK = 5
ACTION_ATTACK = 6

ACTION_NAMES: dict[int, str] = {
    ACTION_NONE: "idle",
    ACTION_BREAK: "break",
    ACTION_PLACE: "place",
    ACTION_SELECT: "select",
    ACTION_QUIT: "quit",
    ACTION_LOAD_CHUNK: "load_chunk",
    ACTION_ATTACK: "attack",
}

RESULT_NONE = 0
RESULT_BREAK = 1
RESULT_PLACE = 2
RESULT_SELECT = 3
RESULT_QUIT = 4
RESULT_LOAD_CHUNK = 5
RESULT_ATTACK = 6
RESULT_ATTACK_KILL = 7

RUNNING = 0
ACTION = 1
ACTION_X = 2
ACTION_Y = 3
ACTION_Z = 4
SELECTED = 5
INVENTORY_START = 6
INVENTORY_END = INVENTORY_START + BLOCK_COUNT - 1
DIRTY = 14
TICK_DONE = 15
REQUEST_BLOCK = 16
LAST_RESULT = 17
PLAYER_X = 18
PLAYER_Y = 19
PLAYER_Z = 20
CURRENT_CHUNK_X = 21
CURRENT_CHUNK_Y = 22
REQUEST_CHUNK_X = 23
REQUEST_CHUNK_Y = 24
RENDER_MODE = 25
RENDER_REQUEST = 26
DAY_PHASE = 27
DAY_TICK = 28
AMBIENT_LEVEL = 29
DAY_SUBTICK = 30
INPUT_FORWARD = 31
INPUT_BACK = 32
INPUT_LEFT = 33
INPUT_RIGHT = 34
INPUT_JUMP = 35
INPUT_SPRINT = 36
INPUT_ATTACK = 37
VIEW_DIR = 38
PLAYER_GROUNDED = 39
PLAYER_JUMP_LOCK = 40
PLAYER_MOVE_TIMER = 41
MOVE_INTENT = 42
PLAYER_JUMP_REMAINING = 43
PLAYER_VERTICAL_TIMER = 44
PENDING_DROP_ACTIVE = 45
PENDING_DROP_BLOCK = 46
PENDING_DROP_X = 47
PENDING_DROP_Y = 48
PENDING_DROP_Z = 49
CURRENT_CHUNK_X_HI = 50
CURRENT_CHUNK_Y_HI = 51
REQUEST_CHUNK_X_HI = 52
REQUEST_CHUNK_Y_HI = 53

RENDER_MODE_RUST = 0
RENDER_MODE_BRAINFUCK = 1

DAY_PHASE_DAY = 0
DAY_PHASE_DUSK = 1
DAY_PHASE_NIGHT = 2
DAY_PHASE_DAWN = 3

DAY_SKY_COLORS: dict[int, tuple[int, int, int]] = {
    DAY_PHASE_DAY: (113, 186, 255),
    DAY_PHASE_DUSK: (255, 166, 99),
    DAY_PHASE_NIGHT: (24, 32, 74),
    DAY_PHASE_DAWN: (255, 197, 140),
}

DAY_LIGHT_FACTORS: dict[int, int] = {
    DAY_PHASE_DAY: 100,
    DAY_PHASE_DUSK: 72,
    DAY_PHASE_NIGHT: 38,
    DAY_PHASE_DAWN: 86,
}

DAY_SUBTICK_DIVISOR = 20
DAY_LENGTH_TICKS = 120
DAY_TRANSITION_TICKS = 40
DAY_TRANSITION_HALF_TICKS = DAY_TRANSITION_TICKS // 2

AMBIENT_LEVEL_DAY = 3
AMBIENT_LEVEL_DIM = 2
AMBIENT_LEVEL_DARK = 1
AMBIENT_LEVEL_NIGHT = 0

MOVE_INTENT_NONE = 0
MOVE_INTENT_EAST = 1
MOVE_INTENT_SOUTH = 2
MOVE_INTENT_WEST = 3
MOVE_INTENT_NORTH = 4

DROP_START = 54
DROP_SLOT_COUNT = 8
DROP_SLOT_SIZE = 6
DROP_ACTIVE_OFFSET = 0
DROP_BLOCK_OFFSET = 1
DROP_X_OFFSET = 2
DROP_Y_OFFSET = 3
DROP_Z_OFFSET = 4
DROP_AGE_OFFSET = 5
MAX_DROP_AGE = 180

MATERIAL_TABLE_START = DROP_START + DROP_SLOT_COUNT * DROP_SLOT_SIZE
MATERIAL_TABLE_SIZE = BLOCK_COUNT * FACE_COUNT
MOB_START = MATERIAL_TABLE_START + MATERIAL_TABLE_SIZE
MOB_SLOT_COUNT = 2
MOB_SLOT_SIZE = 9
MOB_ACTIVE_OFFSET = 0
MOB_KIND_OFFSET = 1
MOB_X_OFFSET = 2
MOB_Y_OFFSET = 3
MOB_Z_OFFSET = 4
MOB_DIR_OFFSET = 5
MOB_TIMER_OFFSET = 6
MOB_GAIT_OFFSET = 7
MOB_HP_OFFSET = 8

MOB_KIND_SHEEP = 0
MOB_KIND_COW = 1
MOB_KIND_COUNT = 2
MOB_NAMES: dict[int, str] = {
    MOB_KIND_SHEEP: "Sheep",
    MOB_KIND_COW: "Cow",
}

MOB_DIR_EAST = 0
MOB_DIR_SOUTH = 1
MOB_DIR_WEST = 2
MOB_DIR_NORTH = 3
MOB_MOVE_INTERVAL = 18
MOB_GAIT_STEPS = 4
PLAYER_ATTACK_RANGE = 2
PLAYER_JUMP_HEIGHT = 4
PLAYER_JUMP_INTERVAL = 2
PLAYER_FALL_INTERVAL = 2
PLAYER_MOVE_INTERVAL = 6
PLAYER_SPRINT_INTERVAL = 3

MOB_INITIAL_HP: dict[int, int] = {
    MOB_KIND_SHEEP: 2,
    MOB_KIND_COW: 3,
}
MOB_DROP_BLOCK: dict[int, int] = {
    MOB_KIND_SHEEP: LEAVES,
    MOB_KIND_COW: LOG,
}

MOB_PALETTE_BODY = 0
MOB_PALETTE_HEAD = 1
MOB_PALETTE_ACCENT = 2
MOB_PALETTE_DETAIL = 3
MOB_PALETTE_COUNT = 4
MOB_PART_COUNT = 7
MOB_PART_SIZE = 8
MOB_MODEL_SCALE = 16
MOB_KIND_PART_COUNT_OFFSET = 0
MOB_KIND_PALETTE_START_OFFSET = 1
MOB_KIND_PART_START_OFFSET = MOB_KIND_PALETTE_START_OFFSET + MOB_PALETTE_COUNT * 3
MOB_KIND_SIZE = MOB_KIND_PART_START_OFFSET + MOB_PART_COUNT * MOB_PART_SIZE
MOB_PART_PALETTE_OFFSET = 0
MOB_PART_ANIM_OFFSET = 1
MOB_PART_MIN_X_OFFSET = 2
MOB_PART_MIN_Y_OFFSET = 3
MOB_PART_MIN_Z_OFFSET = 4
MOB_PART_MAX_X_OFFSET = 5
MOB_PART_MAX_Y_OFFSET = 6
MOB_PART_MAX_Z_OFFSET = 7

MOB_ANIM_STATIC = 0
MOB_ANIM_BOB = 1
MOB_ANIM_LEG_A = 2
MOB_ANIM_LEG_B = 3

MOB_RENDER_TABLE_START = MOB_START + MOB_SLOT_COUNT * MOB_SLOT_SIZE

MOB_RENDER_DEFS: dict[int, dict[str, object]] = {
    MOB_KIND_SHEEP: {
        "part_count": 6,
        "palettes": (
            (236, 232, 228),
            (250, 246, 242),
            (214, 208, 204),
            (236, 232, 228),
        ),
        "parts": (
            (MOB_PALETTE_BODY, MOB_ANIM_BOB, 2, 3, 6, 14, 13, 15),
            (MOB_PALETTE_HEAD, MOB_ANIM_BOB, 12, 5, 10, 17, 11, 16),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_A, 4, 4, 0, 6, 6, 7),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_B, 4, 10, 0, 6, 12, 7),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_B, 10, 4, 0, 12, 6, 7),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_A, 10, 10, 0, 12, 12, 7),
            (MOB_PALETTE_DETAIL, MOB_ANIM_STATIC, 0, 0, 0, 0, 0, 0),
        ),
    },
    MOB_KIND_COW: {
        "part_count": 7,
        "palettes": (
            (141, 92, 60),
            (159, 110, 74),
            (88, 58, 38),
            (230, 220, 210),
        ),
        "parts": (
            (MOB_PALETTE_BODY, MOB_ANIM_BOB, 2, 3, 6, 14, 13, 15),
            (MOB_PALETTE_HEAD, MOB_ANIM_BOB, 12, 5, 10, 17, 11, 16),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_A, 4, 4, 0, 6, 6, 7),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_B, 4, 10, 0, 6, 12, 7),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_B, 10, 4, 0, 12, 6, 7),
            (MOB_PALETTE_ACCENT, MOB_ANIM_LEG_A, 10, 10, 0, 12, 12, 7),
            (MOB_PALETTE_DETAIL, MOB_ANIM_STATIC, 13, 6, 11, 15, 10, 14),
        ),
    },
}

MOB_COLORS: dict[int, tuple[int, int, int]] = {
    kind: render_def["palettes"][MOB_PALETTE_BODY]  # type: ignore[index]
    for kind, render_def in MOB_RENDER_DEFS.items()
}

SCRATCH_START = 320
SCRATCH_END = 447
WORLD_START = 448
SURFACE_MAP_SIZE = WIDTH * HEIGHT
INTERACT_SCRATCH_COUNT = 8
INTERACT_SCRATCH_START = WORLD_START + WORLD_SIZE
INTERACT_SCRATCH_END = INTERACT_SCRATCH_START + INTERACT_SCRATCH_COUNT - 1
SURFACE_HEIGHT_START = INTERACT_SCRATCH_END + 1
SURFACE_BLOCK_START = SURFACE_HEIGHT_START + SURFACE_MAP_SIZE
FRAME_WIDTH = WIDTH
FRAME_HEIGHT = HEIGHT
FRAMEBUFFER_STRIDE = 3
FRAMEBUFFER_START = SURFACE_BLOCK_START + SURFACE_MAP_SIZE
FRAMEBUFFER_SIZE = FRAME_WIDTH * FRAME_HEIGHT * FRAMEBUFFER_STRIDE
DEFAULT_TAPE_SIZE = 16384

INITIAL_SELECTED = GRASS
INITIAL_INVENTORY_COUNTS = (
    0,   # air
    12,  # grass
    12,  # dirt
    12,  # stone
    8,   # sand
    8,   # gravel
    4,   # log
    8,   # leaves
)


def clamp(value: int, low: int, high: int) -> int:
    return max(low, min(high, value))


def world_index(x: int, y: int, z: int) -> int:
    return z * WIDTH * HEIGHT + y * WIDTH + x


def world_addr(x: int, y: int, z: int) -> int:
    return WORLD_START + world_index(x, y, z)


def surface_index(x: int, y: int) -> int:
    return y * WIDTH + x


def surface_height_cell(x: int, y: int) -> int:
    return SURFACE_HEIGHT_START + surface_index(x, y)


def surface_block_cell(x: int, y: int) -> int:
    return SURFACE_BLOCK_START + surface_index(x, y)


def in_bounds(x: int, y: int, z: int) -> bool:
    return 0 <= x < WIDTH and 0 <= y < HEIGHT and 0 <= z < DEPTH


def world_in_bounds(x: int, y: int, z: int) -> bool:
    return 0 <= z < DEPTH


def chunk_component_bytes(value: int) -> tuple[int, int]:
    packed = value & 0xFFFF
    return packed & 0xFF, (packed >> 8) & 0xFF


def inventory_cell(block_id: int) -> int:
    return INVENTORY_START + block_id


def drop_slot_addr(slot_index: int, field_offset: int = 0) -> int:
    return DROP_START + slot_index * DROP_SLOT_SIZE + field_offset


def material_cell(block_id: int, face: int) -> int:
    return MATERIAL_TABLE_START + block_id * FACE_COUNT + face


def mob_slot_addr(slot_index: int, field_offset: int = 0) -> int:
    return MOB_START + slot_index * MOB_SLOT_SIZE + field_offset


def mob_kind_addr(mob_kind: int) -> int:
    return MOB_RENDER_TABLE_START + mob_kind * MOB_KIND_SIZE


def mob_palette_cell(mob_kind: int, palette_index: int, channel: int) -> int:
    return mob_kind_addr(mob_kind) + MOB_KIND_PALETTE_START_OFFSET + palette_index * 3 + channel


def mob_part_cell(mob_kind: int, part_index: int, field_offset: int) -> int:
    return (
        mob_kind_addr(mob_kind)
        + MOB_KIND_PART_START_OFFSET
        + part_index * MOB_PART_SIZE
        + field_offset
    )


def framebuffer_addr(x: int, y: int, channel: int = 0) -> int:
    return FRAMEBUFFER_START + (y * FRAME_WIDTH + x) * FRAMEBUFFER_STRIDE + channel


def world_to_chunk(x: int, y: int) -> tuple[int, int, int, int]:
    chunk_x, local_x = divmod(x, WIDTH)
    chunk_y, local_y = divmod(y, HEIGHT)
    return chunk_x, chunk_y, local_x, local_y


def chunk_origin(chunk_x: int, chunk_y: int) -> tuple[int, int]:
    return chunk_x * WIDTH, chunk_y * HEIGHT


def tint_rgb(color: tuple[int, int, int], factor_pct: int) -> tuple[int, int, int]:
    return tuple(clamp(int(round(channel * factor_pct / 100.0)), 0, 255) for channel in color)


def phase_sky_color(phase: int) -> tuple[int, int, int]:
    return DAY_SKY_COLORS.get(phase, DAY_SKY_COLORS[DAY_PHASE_DAY])


def phase_block_color(block_id: int, phase: int, shadow: bool = False) -> tuple[int, int, int]:
    base = BLOCK_COLORS.get(block_id, DAY_SKY_COLORS[DAY_PHASE_DAY])
    factor = DAY_LIGHT_FACTORS.get(phase, DAY_LIGHT_FACTORS[DAY_PHASE_DAY]) - (20 if shadow else 0)
    return tint_rgb(base, max(18, factor))


def phase_mob_color(mob_kind: int, phase: int) -> tuple[int, int, int]:
    base = MOB_COLORS.get(mob_kind, (255, 0, 255))
    return tint_rgb(base, DAY_LIGHT_FACTORS.get(phase, DAY_LIGHT_FACTORS[DAY_PHASE_DAY]))


def _lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def _fade(t: float) -> float:
    return t * t * (3.0 - 2.0 * t)


def _hash_coords(x: int, y: int, seed: int) -> float:
    value = (x * 374761393 + y * 668265263 + seed * 362437) & 0xFFFFFFFF
    value ^= value >> 13
    value = (value * 1274126177) & 0xFFFFFFFF
    value ^= value >> 16
    return value / 0xFFFFFFFF


def value_noise_2d(x: float, y: float, scale: float, seed: int) -> float:
    sample_x = x / scale
    sample_y = y / scale
    x0 = math.floor(sample_x)
    y0 = math.floor(sample_y)
    x1 = x0 + 1
    y1 = y0 + 1
    fx = _fade(sample_x - x0)
    fy = _fade(sample_y - y0)

    n00 = _hash_coords(x0, y0, seed) * 2.0 - 1.0
    n10 = _hash_coords(x1, y0, seed) * 2.0 - 1.0
    n01 = _hash_coords(x0, y1, seed) * 2.0 - 1.0
    n11 = _hash_coords(x1, y1, seed) * 2.0 - 1.0

    nx0 = _lerp(n00, n10, fx)
    nx1 = _lerp(n01, n11, fx)
    return _lerp(nx0, nx1, fy)


def fractal_noise_2d(
    x: float,
    y: float,
    base_scale: float,
    octaves: int,
    persistence: float,
    seed: int,
) -> float:
    total = 0.0
    amplitude = 1.0
    amplitude_sum = 0.0
    scale = base_scale
    for octave in range(octaves):
        total += value_noise_2d(x, y, scale, seed + octave * 97) * amplitude
        amplitude_sum += amplitude
        amplitude *= persistence
        scale = max(2.0, scale * 0.5)
    return total / amplitude_sum if amplitude_sum else 0.0


def surface_height(x: int, y: int) -> int:
    broad = fractal_noise_2d(x + 0.35, y + 0.72, 46.0, 4, 0.55, 17)
    detail = fractal_noise_2d(x + 4.8, y + 2.1, 14.0, 3, 0.58, 71)
    ridge = 1.0 - abs(fractal_noise_2d(x + 1.7, y + 7.9, 18.0, 2, 0.55, 113))
    height = 6.6 + broad * 2.8 + detail * 1.2 + (ridge - 0.5) * 1.8
    return clamp(int(round(height)), 2, 12)


def _local_slope(heights: list[list[int]], x: int, y: int) -> int:
    current = heights[y][x]
    slope = 0
    for offset_y in (-1, 0, 1):
        for offset_x in (-1, 0, 1):
            if offset_x == 0 and offset_y == 0:
                continue
            nx = x + offset_x
            ny = y + offset_y
            if 0 <= nx < WORLD_BLOCK_WIDTH and 0 <= ny < WORLD_BLOCK_HEIGHT:
                slope = max(slope, abs(current - heights[ny][nx]))
    return slope


def _surface_block(heights: list[list[int]], x: int, y: int) -> int:
    surface = heights[y][x]
    slope = _local_slope(heights, x, y)
    coarse = fractal_noise_2d(x + 11.3, y + 4.8, 12.0, 2, 0.55, 241)
    fine = fractal_noise_2d(x + 0.2, y + 0.4, 5.5, 1, 0.5, 313)

    if surface <= 5 and coarse > -0.08:
        return SAND
    if slope >= 3 and coarse > -0.1:
        return GRAVEL
    if surface >= 10 and fine > -0.05:
        return STONE
    if coarse > 0.65 and surface <= 6:
        return GRAVEL
    return GRASS


def _global_index(x: int, y: int, z: int) -> int:
    return z * WORLD_BLOCK_WIDTH * WORLD_BLOCK_HEIGHT + y * WORLD_BLOCK_WIDTH + x


def _set_block_if_air(world: list[int], x: int, y: int, z: int, block_id: int) -> None:
    if world_in_bounds(x, y, z) and world[_global_index(x, y, z)] == AIR:
        world[_global_index(x, y, z)] = block_id


def _place_tree(world: list[int], x: int, y: int, surface_z: int, trunk_height: int) -> None:
    top_z = surface_z + trunk_height
    for z in range(surface_z + 1, top_z + 1):
        if world_in_bounds(x, y, z):
            world[_global_index(x, y, z)] = LOG

    for offset_z in (0, 1):
        layer_z = top_z + offset_z
        for offset_y in (-1, 0, 1):
            for offset_x in (-1, 0, 1):
                if offset_z == 1 and abs(offset_x) + abs(offset_y) > 1:
                    continue
                if offset_x == 0 and offset_y == 0:
                    continue
                _set_block_if_air(world, x + offset_x, y + offset_y, layer_z, LEAVES)

    _set_block_if_air(world, x, y, top_z + 2, LEAVES)


def generate_chunk_library() -> dict[tuple[int, int], list[int]]:
    heights = [
        [surface_height(x, y) for x in range(WORLD_BLOCK_WIDTH)]
        for y in range(WORLD_BLOCK_HEIGHT)
    ]
    top_blocks = [
        [_surface_block(heights, x, y) for x in range(WORLD_BLOCK_WIDTH)]
        for y in range(WORLD_BLOCK_HEIGHT)
    ]
    world = [AIR] * (WORLD_BLOCK_WIDTH * WORLD_BLOCK_HEIGHT * DEPTH)

    for y in range(WORLD_BLOCK_HEIGHT):
        for x in range(WORLD_BLOCK_WIDTH):
            surface = heights[y][x]
            top_block = top_blocks[y][x]
            for z in range(DEPTH):
                if z > surface:
                    block_id = AIR
                elif z == surface:
                    block_id = top_block
                elif top_block in (SAND, GRAVEL) and z >= surface - 1:
                    block_id = top_block
                elif top_block == GRASS and z >= surface - 1:
                    block_id = DIRT
                else:
                    block_id = STONE
                world[_global_index(x, y, z)] = block_id

    tree_sites: list[tuple[int, int]] = []
    for y in range(3, WORLD_BLOCK_HEIGHT - 3):
        for x in range(3, WORLD_BLOCK_WIDTH - 3):
            surface = heights[y][x]
            if top_blocks[y][x] != GRASS or surface < 4 or surface > 10:
                continue
            if any(abs(x - tx) <= 3 and abs(y - ty) <= 3 for tx, ty in tree_sites):
                continue
            tree_noise = fractal_noise_2d(x + 3.7, y + 8.6, 10.0, 2, 0.55, 701)
            if tree_noise < 0.38:
                continue
            if surface < max(
                heights[ny][nx]
                for ny in range(y - 1, y + 2)
                for nx in range(x - 1, x + 2)
                if 0 <= nx < WORLD_BLOCK_WIDTH and 0 <= ny < WORLD_BLOCK_HEIGHT
            ):
                continue
            trunk_height = 4 if surface <= 8 and _hash_coords(x, y, 911) > 0.55 else 3
            if surface + trunk_height + 2 >= DEPTH:
                trunk_height = 3
            if surface + trunk_height + 2 >= DEPTH:
                continue
            tree_sites.append((x, y))
            _place_tree(world, x, y, surface, trunk_height)

    chunks: dict[tuple[int, int], list[int]] = {}
    for chunk_y in range(WORLD_CHUNKS_Y):
        for chunk_x in range(WORLD_CHUNKS_X):
            blocks: list[int] = []
            origin_x, origin_y = chunk_origin(chunk_x, chunk_y)
            for z in range(DEPTH):
                for local_y in range(HEIGHT):
                    for local_x in range(WIDTH):
                        global_x = origin_x + local_x
                        global_y = origin_y + local_y
                        blocks.append(world[_global_index(global_x, global_y, z)])
            chunks[(chunk_x, chunk_y)] = blocks

    return chunks
