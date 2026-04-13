#!/usr/bin/env python3
from __future__ import annotations

import os
import sys
import tempfile
from contextlib import contextmanager
from pathlib import Path
from typing import Callable, Iterator

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from braincraft_protocol import (
    ACTION,
    ACTION_ATTACK,
    ACTION_NONE,
    ACTION_BREAK,
    ACTION_LOAD_CHUNK,
    ACTION_PLACE,
    ACTION_QUIT,
    ACTION_SELECT,
    ACTION_X,
    ACTION_Y,
    ACTION_Z,
    AIR,
    AMBIENT_LEVEL,
    AMBIENT_LEVEL_DARK,
    AMBIENT_LEVEL_DAY,
    AMBIENT_LEVEL_DIM,
    AMBIENT_LEVEL_NIGHT,
    BLOCK_COLORS,
    BLOCK_FACE_MATERIALS,
    BLOCK_COUNT,
    CURRENT_CHUNK_X,
    CURRENT_CHUNK_X_HI,
    CURRENT_CHUNK_Y,
    CURRENT_CHUNK_Y_HI,
    DAY_PHASE,
    DAY_PHASE_DAWN,
    DAY_PHASE_DAY,
    DAY_PHASE_DUSK,
    DAY_PHASE_NIGHT,
    DAY_SUBTICK,
    DAY_SUBTICK_DIVISOR,
    DAY_LENGTH_TICKS,
    DAY_TICK,
    DAY_TRANSITION_HALF_TICKS,
    DAY_TRANSITION_TICKS,
    DIRT,
    INPUT_ATTACK,
    INPUT_BACK,
    INPUT_FORWARD,
    INPUT_JUMP,
    INPUT_LEFT,
    INPUT_RIGHT,
    INPUT_SPRINT,
    INTERACT_SCRATCH_START,
    FACE_BOTTOM,
    FACE_SIDE,
    FACE_TOP,
    FRAMEBUFFER_SIZE,
    FRAMEBUFFER_START,
    DROP_ACTIVE_OFFSET,
    DROP_AGE_OFFSET,
    DROP_BLOCK_OFFSET,
    DROP_SLOT_COUNT,
    DROP_X_OFFSET,
    DROP_Y_OFFSET,
    DROP_Z_OFFSET,
    DEPTH,
    DIRTY,
    GRASS,
    GRAVEL,
    HEIGHT,
    INITIAL_INVENTORY_COUNTS,
    INITIAL_SELECTED,
    LAST_RESULT,
    LEAVES,
    LOG,
    MAX_DROP_AGE,
    MOVE_INTENT,
    MOVE_INTENT_EAST,
    MOVE_INTENT_NORTH,
    MOVE_INTENT_NONE,
    MOVE_INTENT_SOUTH,
    MOVE_INTENT_WEST,
    MOB_ACTIVE_OFFSET,
    MOB_DIR_EAST,
    MOB_GAIT_OFFSET,
    MOB_GAIT_STEPS,
    MOB_DIR_NORTH,
    MOB_DIR_OFFSET,
    MOB_DIR_SOUTH,
    MOB_DIR_WEST,
    MOB_DROP_BLOCK,
    MOB_HP_OFFSET,
    MOB_INITIAL_HP,
    MOB_KIND_COW,
    MOB_KIND_PART_COUNT_OFFSET,
    MOB_KIND_OFFSET,
    MOB_KIND_SHEEP,
    MOB_MOVE_INTERVAL,
    MOB_PALETTE_COUNT,
    MOB_PART_COUNT,
    MOB_PART_ANIM_OFFSET,
    MOB_PART_MAX_X_OFFSET,
    MOB_PART_MAX_Y_OFFSET,
    MOB_PART_MAX_Z_OFFSET,
    MOB_PART_MIN_X_OFFSET,
    MOB_PART_MIN_Y_OFFSET,
    MOB_PART_MIN_Z_OFFSET,
    MOB_PART_PALETTE_OFFSET,
    MOB_RENDER_DEFS,
    MOB_SLOT_COUNT,
    MOB_TIMER_OFFSET,
    MOB_X_OFFSET,
    MOB_Y_OFFSET,
    MOB_Z_OFFSET,
    REQUEST_CHUNK_X,
    REQUEST_CHUNK_Y,
    PLACEABLE_BLOCKS,
    PENDING_DROP_ACTIVE,
    PENDING_DROP_BLOCK,
    PENDING_DROP_X,
    PENDING_DROP_Y,
    PENDING_DROP_Z,
    PLAYER_X,
    PLAYER_Y,
    PLAYER_Z,
    PLAYER_ATTACK_RANGE,
    PLAYER_FALL_INTERVAL,
    PLAYER_GROUNDED,
    PLAYER_JUMP_HEIGHT,
    PLAYER_JUMP_INTERVAL,
    PLAYER_JUMP_LOCK,
    PLAYER_JUMP_REMAINING,
    PLAYER_MOVE_INTERVAL,
    PLAYER_MOVE_TIMER,
    PLAYER_SPRINT_INTERVAL,
    PLAYER_VERTICAL_TIMER,
    RENDER_MODE,
    RENDER_MODE_BRAINFUCK,
    RENDER_REQUEST,
    REQUEST_BLOCK,
    RESULT_ATTACK,
    RESULT_ATTACK_KILL,
    RESULT_BREAK,
    RESULT_LOAD_CHUNK,
    RESULT_PLACE,
    RESULT_QUIT,
    RESULT_SELECT,
    RUNNING,
    SAND,
    SCRATCH_END,
    SCRATCH_START,
    SELECTED,
    SOLID_BLOCKS,
    SPAWN_CHUNK_X,
    SPAWN_CHUNK_Y,
    STONE,
    SURFACE_MAP_SIZE,
    TICK_DONE,
    VIEW_DIR,
    WIDTH,
    WORLD_START,
    WORLD_SIZE,
    REQUEST_CHUNK_X_HI,
    REQUEST_CHUNK_Y_HI,
    chunk_component_bytes,
    drop_slot_addr,
    framebuffer_addr,
    fractal_noise_2d,
    inventory_cell,
    material_cell,
    mob_kind_addr,
    mob_palette_cell,
    mob_part_cell,
    mob_slot_addr,
    phase_block_color,
    phase_mob_color,
    phase_sky_color,
    surface_block_cell,
    surface_height_cell,
    world_addr,
    world_index,
)

OUTPUT_PATH = ROOT / "game.bf"
OUTPUT_WRAP_WIDTH = 120
INTERACT_FLAG_A = INTERACT_SCRATCH_START
INTERACT_TMP_A = INTERACT_SCRATCH_START + 1
INTERACT_RESTORE_A = INTERACT_SCRATCH_START + 2
INTERACT_FLAG_B = INTERACT_SCRATCH_START + 3
INTERACT_TMP_B = INTERACT_SCRATCH_START + 4
INTERACT_RESTORE_B = INTERACT_SCRATCH_START + 5
INTERACT_TMP_C = INTERACT_SCRATCH_START + 6
INTERACT_RESTORE_C = INTERACT_SCRATCH_START + 7

SPAWN_LOCAL_X = WIDTH // 2
SPAWN_LOCAL_Y = HEIGHT // 2
SPAWN_PLAYER_Z = 0
GROUND_SURFACE_BLOCKS = (GRASS, DIRT, STONE, SAND, GRAVEL)
TREE_CANDIDATE_POSITIONS = (
    (3, 3),
    (8, 3),
    (12, 4),
    (5, 7),
    (10, 8),
    (3, 11),
    (8, 12),
    (12, 12),
)
MOB_CANDIDATE_POSITIONS = (
    (4, 5),
    (8, 8),
    (10, 5),
)


def local_height_offset(x: int, y: int) -> int:
    if x in (0, WIDTH - 1) or y in (0, HEIGHT - 1):
        return 0
    broad = fractal_noise_2d(x + 0.35, y + 0.81, 6.0, 2, 0.58, 911)
    ridge = 1.0 - abs(fractal_noise_2d(x + 3.4, y + 1.7, 4.0, 1, 0.5, 1237))
    wobble = int(round(broad * 1.8 + (ridge - 0.5) * 1.4))
    if x in (1, WIDTH - 2) or y in (1, HEIGHT - 2):
        wobble = int(round(wobble * 0.5))
    return max(-2, min(2, wobble))


LOCAL_HEIGHT_OFFSETS = tuple(
    tuple(local_height_offset(x, y) for x in range(WIDTH))
    for y in range(HEIGHT)
)
HEIGHT_BLEND_AXIS_SCALE = 5
HEIGHT_BLEND_TOTAL = HEIGHT_BLEND_AXIS_SCALE * HEIGHT_BLEND_AXIS_SCALE


def runtime_height_weights(x: int, y: int) -> tuple[int, int, int, int]:
    east = round(x * HEIGHT_BLEND_AXIS_SCALE / (WIDTH - 1))
    south = round(y * HEIGHT_BLEND_AXIS_SCALE / (HEIGHT - 1))
    west = HEIGHT_BLEND_AXIS_SCALE - east
    north = HEIGHT_BLEND_AXIS_SCALE - south
    return (
        west * north,
        east * north,
        west * south,
        east * south,
    )


def _fill_pattern_column(blocks: list[int], x: int, y: int, height: int, top_block: int) -> None:
    for z in range(DEPTH):
        if z > height:
            block_id = AIR
        elif z == height:
            block_id = top_block
        elif z == height - 1 and top_block == GRASS:
            block_id = DIRT
        elif z == height - 1 and top_block in (SAND, GRAVEL):
            block_id = top_block
        else:
            block_id = STONE
        blocks[world_index(x, y, z)] = block_id


def _pattern_place_tree(blocks: list[int], x: int, y: int, surface_z: int) -> None:
    top_z = surface_z + 3
    for z in range(surface_z + 1, min(top_z + 1, DEPTH)):
        blocks[world_index(x, y, z)] = LOG
    for offset_z in (0, 1):
        layer_z = top_z + offset_z
        if layer_z >= DEPTH:
            continue
        for offset_y in (-1, 0, 1):
            for offset_x in (-1, 0, 1):
                if offset_z == 1 and abs(offset_x) + abs(offset_y) > 1:
                    continue
                if offset_x == 0 and offset_y == 0:
                    continue
                target_x = x + offset_x
                target_y = y + offset_y
                if 0 <= target_x < WIDTH and 0 <= target_y < HEIGHT:
                    blocks[world_index(target_x, target_y, layer_z)] = LEAVES
    if top_z + 2 < DEPTH:
        blocks[world_index(x, y, top_z + 2)] = LEAVES


def build_runtime_chunk_pattern(kind: int) -> list[int]:
    blocks = [AIR] * WORLD_SIZE
    for y in range(HEIGHT):
        for x in range(WIDTH):
            height = 4
            top_block = GRASS
            if kind == 0:
                if 4 <= x <= 11 and 4 <= y <= 11:
                    height = 5
            elif kind == 1:
                if 6 <= x <= 9:
                    height = 7
                elif 4 <= x <= 11:
                    height = 6
            elif kind == 2:
                top_block = SAND
                if 6 <= y <= 9:
                    height = 6
                    top_block = GRAVEL
                elif 4 <= y <= 11:
                    height = 5
            else:
                top_block = STONE
                if 5 <= x <= 10 and 5 <= y <= 10:
                    height = 8
                elif 3 <= x <= 12 and 3 <= y <= 12:
                    height = 6
                    top_block = GRASS
            _fill_pattern_column(blocks, x, y, height, top_block)
    return blocks


RUNTIME_CHUNK_PATTERNS = tuple(build_runtime_chunk_pattern(kind) for kind in range(4))


def parse_program_byte_limit() -> int | None:
    raw_value = os.environ.get("BRAINCRAFT_MAX_PROGRAM_BYTES", "").strip()
    if not raw_value or raw_value == "0":
        return None
    return int(raw_value)


SAFE_PROGRAM_BYTE_LIMIT = parse_program_byte_limit()


class BFBuilder:
    def __init__(self) -> None:
        self.ptr = 0
        self.scratch_pool = list(range(SCRATCH_END, SCRATCH_START - 1, -1))
        self.max_program_bytes = SAFE_PROGRAM_BYTE_LIMIT
        self.program_bytes = 0
        self.current_line_width = 0
        temp_file = tempfile.NamedTemporaryFile(
            mode="w",
            encoding="ascii",
            delete=False,
            dir=ROOT,
            prefix="game-",
            suffix=".bf.tmp",
        )
        self.temp_path = Path(temp_file.name)
        self._output = temp_file

    def emit(self, chunk: str) -> None:
        if not chunk:
            return
        next_size = self.program_bytes + len(chunk)
        if self.max_program_bytes is not None and next_size > self.max_program_bytes:
            raise RuntimeError(
                "generated Brainfuck program exceeded the safe size limit "
                f"({self.max_program_bytes:,} bytes). "
                "Refine the generator before rebuilding."
            )
        self.program_bytes = next_size
        self._write_wrapped(chunk)

    def _write_wrapped(self, chunk: str) -> None:
        start = 0
        while start < len(chunk):
            if self.current_line_width == OUTPUT_WRAP_WIDTH:
                self._output.write("\n")
                self.current_line_width = 0
            remaining_on_line = OUTPUT_WRAP_WIDTH - self.current_line_width
            take = min(remaining_on_line, len(chunk) - start)
            self._output.write(chunk[start : start + take])
            self.current_line_width += take
            start += take

    def finish(self, output_path: Path) -> None:
        if self.current_line_width != 0:
            self._output.write("\n")
            self.current_line_width = 0
        self._output.close()
        self.temp_path.replace(output_path)

    def cleanup(self) -> None:
        if not self._output.closed:
            self._output.close()
        if self.temp_path.exists():
            self.temp_path.unlink()

    def move_to(self, addr: int) -> None:
        delta = addr - self.ptr
        if delta > 0:
            self.emit(">" * delta)
        elif delta < 0:
            self.emit("<" * (-delta))
        self.ptr = addr

    def add_delta(self, delta: int) -> None:
        if delta > 0:
            self.emit("+" * delta)
        elif delta < 0:
            self.emit("-" * (-delta))

    def clear_cell(self, addr: int) -> None:
        self.move_to(addr)
        self.emit("[-]")

    def set_cell(self, addr: int, value: int) -> None:
        self.clear_cell(addr)
        self.add_delta(value)

    def copy_cell(self, src: int, dst: int, temp: int) -> None:
        self.clear_cell(dst)
        self.clear_cell(temp)
        self.move_to(src)
        self.emit("[")
        self.emit("-")
        self.move_to(dst)
        self.emit("+")
        self.move_to(temp)
        self.emit("+")
        self.move_to(src)
        self.emit("]")
        self.move_to(temp)
        self.emit("[")
        self.emit("-")
        self.move_to(src)
        self.emit("+")
        self.move_to(temp)
        self.emit("]")
        self.move_to(src)

    @contextmanager
    def reserve(self, count: int) -> Iterator[list[int]]:
        if count > len(self.scratch_pool):
            raise RuntimeError("scratch pool exhausted")
        cells = [self.scratch_pool.pop() for _ in range(count)]
        try:
            yield cells
        finally:
            for cell in reversed(cells):
                self.scratch_pool.append(cell)

    def if_nonzero(self, cell: int, body: Callable[[], None]) -> None:
        self.move_to(cell)
        self.emit("[[-]")
        body()
        self.move_to(cell)
        self.emit("]")

    def if_nonzero_cell(self, cell: int, body: Callable[[], None]) -> None:
        with self.reserve(2) as (tmp, restore):
            self.copy_cell(cell, tmp, restore)
            self.if_nonzero(tmp, body)

    def if_equal_const(self, cell: int, value: int, body: Callable[[], None]) -> None:
        with self.reserve(3) as (flag, tmp, restore):
            self.set_cell(flag, 1)
            self.copy_cell(cell, tmp, restore)
            self.move_to(tmp)
            self.add_delta(-value)
            self.move_to(tmp)
            self.emit("[[-]")
            self.clear_cell(flag)
            self.move_to(tmp)
            self.emit("]")
            self.if_nonzero(flag, body)

    def if_not_equal_const(self, cell: int, value: int, body: Callable[[], None]) -> None:
        with self.reserve(2) as (tmp, restore):
            self.copy_cell(cell, tmp, restore)
            self.move_to(tmp)
            self.add_delta(-value)
            self.if_nonzero(tmp, body)

    def if_equal_cells(self, left_cell: int, right_cell: int, body: Callable[[], None]) -> None:
        with self.reserve(5) as (flag, left_copy, right_copy, restore_left, restore_right):
            self.set_cell(flag, 1)
            self.copy_cell(left_cell, left_copy, restore_left)
            self.copy_cell(right_cell, right_copy, restore_right)
            self.move_to(right_copy)
            self.emit("[")
            self.emit("-")
            self.move_to(left_copy)
            self.emit("-")
            self.move_to(right_copy)
            self.emit("]")
            self.if_nonzero(left_copy, lambda: self.clear_cell(flag))
            self.if_nonzero(flag, body)

def increment_cell(builder: BFBuilder, addr: int) -> None:
    builder.move_to(addr)
    builder.emit("+")


def decrement_cell(builder: BFBuilder, addr: int) -> None:
    builder.move_to(addr)
    builder.emit("-")


def add_cell_scaled(
    builder: BFBuilder,
    src: int,
    dst: int,
    scale: int,
    tmp: int,
    restore: int,
) -> None:
    if scale <= 0:
        return
    builder.copy_cell(src, tmp, restore)
    builder.move_to(tmp)
    builder.emit("[")
    builder.emit("-")
    builder.move_to(dst)
    builder.emit("+" * scale)
    builder.move_to(tmp)
    builder.emit("]")


def reduce_cell_mod_const(
    builder: BFBuilder,
    cell: int,
    modulus: int,
    tmp: int,
    restore: int,
) -> None:
    builder.copy_cell(cell, tmp, restore)
    builder.clear_cell(cell)
    builder.move_to(tmp)
    builder.emit("[")
    builder.emit("-")
    increment_cell(builder, cell)
    builder.if_equal_const(cell, modulus, lambda: builder.clear_cell(cell))
    builder.move_to(tmp)
    builder.emit("]")


def copy_cell_add_const(builder: BFBuilder, src: int, dst: int, temp: int, delta: int) -> None:
    builder.copy_cell(src, dst, temp)
    builder.move_to(dst)
    builder.add_delta(delta)


def copy_chunk_component_plus_one(
    builder: BFBuilder,
    src_lo: int,
    src_hi: int,
    dst_lo: int,
    dst_hi: int,
    copy_tmp: int,
    copy_restore: int,
) -> None:
    builder.copy_cell(src_lo, dst_lo, copy_tmp)
    builder.copy_cell(src_hi, dst_hi, copy_restore)
    builder.if_equal_const(src_lo, 255, lambda: increment_cell(builder, dst_hi))
    increment_cell(builder, dst_lo)


def emit_divide_cell_by_const(
    builder: BFBuilder,
    src: int,
    dst: int,
    divisor: int,
    counter: int,
) -> None:
    builder.clear_cell(dst)
    builder.clear_cell(counter)
    builder.move_to(src)
    builder.emit("[")
    builder.emit("-")
    increment_cell(builder, counter)
    builder.if_equal_const(
        counter,
        divisor,
        lambda: (
            builder.clear_cell(counter),
            increment_cell(builder, dst),
        ),
    )
    builder.move_to(src)
    builder.emit("]")
    builder.clear_cell(counter)


def if_equal_const_with(
    builder: BFBuilder,
    cell: int,
    value: int,
    flag: int,
    tmp: int,
    restore: int,
    body: Callable[[], None],
) -> None:
    builder.set_cell(flag, 1)
    builder.copy_cell(cell, tmp, restore)
    builder.move_to(tmp)
    builder.add_delta(-value)
    builder.move_to(tmp)
    builder.emit("[[-]")
    builder.clear_cell(flag)
    builder.move_to(tmp)
    builder.emit("]")
    builder.if_nonzero(flag, body)


def if_not_equal_const_with(
    builder: BFBuilder,
    cell: int,
    value: int,
    tmp: int,
    restore: int,
    body: Callable[[], None],
) -> None:
    builder.copy_cell(cell, tmp, restore)
    builder.move_to(tmp)
    builder.add_delta(-value)
    builder.if_nonzero(tmp, body)


def if_equal_cells_with(
    builder: BFBuilder,
    left_cell: int,
    right_cell: int,
    flag: int,
    left_copy: int,
    right_copy: int,
    restore_left: int,
    restore_right: int,
    body: Callable[[], None],
) -> None:
    builder.set_cell(flag, 1)
    builder.copy_cell(left_cell, left_copy, restore_left)
    builder.copy_cell(right_cell, right_copy, restore_right)
    builder.move_to(right_copy)
    builder.emit("[")
    builder.emit("-")
    builder.move_to(left_copy)
    builder.emit("-")
    builder.move_to(right_copy)
    builder.emit("]")
    builder.if_nonzero(left_copy, lambda: builder.clear_cell(flag))
    builder.if_nonzero(flag, body)


def if_not_equal_cells_with(
    builder: BFBuilder,
    left_cell: int,
    right_cell: int,
    flag: int,
    left_copy: int,
    right_copy: int,
    restore_left: int,
    restore_right: int,
    body: Callable[[], None],
) -> None:
    builder.set_cell(flag, 1)
    builder.copy_cell(left_cell, left_copy, restore_left)
    builder.copy_cell(right_cell, right_copy, restore_right)
    builder.move_to(right_copy)
    builder.emit("[")
    builder.emit("-")
    builder.move_to(left_copy)
    builder.emit("-")
    builder.move_to(right_copy)
    builder.emit("]")
    builder.if_nonzero(left_copy, lambda: builder.clear_cell(flag))
    builder.if_equal_const(flag, 0, body)


def clear_drop_slot(builder: BFBuilder, slot_index: int) -> None:
    for offset in (
        DROP_ACTIVE_OFFSET,
        DROP_BLOCK_OFFSET,
        DROP_X_OFFSET,
        DROP_Y_OFFSET,
        DROP_Z_OFFSET,
        DROP_AGE_OFFSET,
    ):
        builder.clear_cell(drop_slot_addr(slot_index, offset))


def clear_all_drop_slots(builder: BFBuilder) -> None:
    for slot_index in range(DROP_SLOT_COUNT):
        clear_drop_slot(builder, slot_index)


def clear_mob_slot(builder: BFBuilder, slot_index: int) -> None:
    for offset in (
        MOB_ACTIVE_OFFSET,
        MOB_KIND_OFFSET,
        MOB_X_OFFSET,
        MOB_Y_OFFSET,
        MOB_Z_OFFSET,
        MOB_DIR_OFFSET,
        MOB_TIMER_OFFSET,
        MOB_GAIT_OFFSET,
        MOB_HP_OFFSET,
    ):
        builder.clear_cell(mob_slot_addr(slot_index, offset))


def clear_all_mob_slots(builder: BFBuilder) -> None:
    for slot_index in range(MOB_SLOT_COUNT):
        clear_mob_slot(builder, slot_index)


def chunk_surface_block(blocks: list[int], x: int, y: int) -> tuple[int, int]:
    for z in range(DEPTH - 1, -1, -1):
        block_id = blocks[z * WIDTH * HEIGHT + y * WIDTH + x]
        if block_id != AIR:
            return z, block_id
    return 0, AIR


def init_surface_map(builder: BFBuilder, blocks: list[int]) -> None:
    for y in range(HEIGHT):
        for x in range(WIDTH):
            z, block_id = chunk_surface_block(blocks, x, y)
            builder.set_cell(surface_height_cell(x, y), z)
            builder.set_cell(surface_block_cell(x, y), block_id)

MOB_GROUND_BLOCKS = (GRASS, DIRT, STONE, SAND, GRAVEL)
MOB_KIND_SEQUENCE = (MOB_KIND_SHEEP, MOB_KIND_COW, MOB_KIND_SHEEP, MOB_KIND_COW)
MOB_DIRECTION_SEQUENCE = (MOB_DIR_EAST, MOB_DIR_SOUTH, MOB_DIR_WEST, MOB_DIR_NORTH)
MOB_CENTER_OFFSETS = (
    (0, 0),
    (-2, 0),
    (2, 0),
    (0, -2),
    (0, 2),
    (-3, -2),
    (3, 2),
    (-3, 2),
    (3, -2),
    (-4, 0),
    (4, 0),
    (0, -4),
    (0, 4),
)


def mob_surface_z(blocks: list[int], x: int, y: int) -> int | None:
    for z in range(DEPTH - 2, -1, -1):
        block_id = blocks[z * WIDTH * HEIGHT + y * WIDTH + x]
        if block_id in MOB_GROUND_BLOCKS:
            return z + 1
    return None


def seeded_chunk_mobs(chunk_x: int, chunk_y: int) -> list[tuple[int, int, int, int, int]]:
    blocks = CHUNK_LIBRARY[(chunk_x, chunk_y)]
    candidates: list[tuple[int, int, int]] = []
    seen: set[tuple[int, int]] = set()
    center_x = WIDTH // 2
    center_y = HEIGHT // 2
    rotation = (chunk_x * 3 + chunk_y * 5) % len(MOB_CENTER_OFFSETS)
    center_offsets = MOB_CENTER_OFFSETS[rotation:] + MOB_CENTER_OFFSETS[:rotation]

    def try_add_candidate(x: int, y: int) -> None:
        if len(candidates) >= MOB_SLOT_COUNT:
            return
        if x <= 1 or y <= 1 or x >= WIDTH - 2 or y >= HEIGHT - 2:
            return
        if (x, y) in seen:
            return
        z = mob_surface_z(blocks, x, y)
        if z is None:
            return
        seen.add((x, y))
        candidates.append((x, y, z))

    for dx, dy in center_offsets:
        try_add_candidate(center_x + dx, center_y + dy)

    start = (chunk_x * 37 + chunk_y * 53) % (WIDTH * HEIGHT)
    for offset in range(WIDTH * HEIGHT):
        if len(candidates) >= MOB_SLOT_COUNT:
            break
        index = (start + offset) % (WIDTH * HEIGHT)
        try_add_candidate(index % WIDTH, index // WIDTH)

    while len(candidates) < MOB_SLOT_COUNT:
        fallback_index = len(candidates)
        fallback_x = 4 + (fallback_index % 2) * 6
        fallback_y = 4 + (fallback_index // 2) * 6
        fallback_z = mob_surface_z(blocks, fallback_x, fallback_y) or 1
        candidates.append((fallback_x, fallback_y, fallback_z))

    return [
        (
            MOB_KIND_SEQUENCE[slot_index % len(MOB_KIND_SEQUENCE)],
            candidates[slot_index][0],
            candidates[slot_index][1],
            candidates[slot_index][2],
            MOB_DIRECTION_SEQUENCE[slot_index % len(MOB_DIRECTION_SEQUENCE)],
        )
        for slot_index in range(MOB_SLOT_COUNT)
    ]


def set_mob_slot(
    builder: BFBuilder,
    slot_index: int,
    mob_kind: int,
    x: int,
    y: int,
    z: int,
    direction: int,
) -> None:
    builder.set_cell(mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET), 1)
    builder.set_cell(mob_slot_addr(slot_index, MOB_KIND_OFFSET), mob_kind)
    builder.set_cell(mob_slot_addr(slot_index, MOB_X_OFFSET), x)
    builder.set_cell(mob_slot_addr(slot_index, MOB_Y_OFFSET), y)
    builder.set_cell(mob_slot_addr(slot_index, MOB_Z_OFFSET), z)
    builder.set_cell(mob_slot_addr(slot_index, MOB_DIR_OFFSET), direction)
    builder.clear_cell(mob_slot_addr(slot_index, MOB_TIMER_OFFSET))
    builder.clear_cell(mob_slot_addr(slot_index, MOB_GAIT_OFFSET))
    builder.set_cell(mob_slot_addr(slot_index, MOB_HP_OFFSET), MOB_INITIAL_HP[mob_kind])


def seed_chunk_mobs(builder: BFBuilder, chunk_x: int, chunk_y: int) -> None:
    clear_all_mob_slots(builder)
    for slot_index, (mob_kind, x, y, z, direction) in enumerate(seeded_chunk_mobs(chunk_x, chunk_y)):
        set_mob_slot(builder, slot_index, mob_kind, x, y, z, direction)


def emit_set_coord_hash(
    builder: BFBuilder,
    chunk_x_lo: int,
    chunk_x_hi: int,
    chunk_y_lo: int,
    chunk_y_hi: int,
    salt: int,
    modulus: int,
    dst: int,
) -> None:
    builder.set_cell(dst, salt % 256)
    with builder.reserve(2) as (tmp, restore):
        add_cell_scaled(builder, chunk_x_lo, dst, 3, tmp, restore)
        add_cell_scaled(builder, chunk_x_hi, dst, 5, tmp, restore)
        add_cell_scaled(builder, chunk_y_lo, dst, 7, tmp, restore)
        add_cell_scaled(builder, chunk_y_hi, dst, 11, tmp, restore)
    with builder.reserve(2) as (tmp, restore):
        reduce_cell_mod_const(builder, dst, modulus, tmp, restore)


def emit_compute_runtime_corner_height(
    builder: BFBuilder,
    chunk_x_lo: int,
    chunk_x_hi: int,
    chunk_y_lo: int,
    chunk_y_hi: int,
    salt: int,
    dst: int,
) -> None:
    emit_set_coord_hash(
        builder,
        chunk_x_lo,
        chunk_x_hi,
        chunk_y_lo,
        chunk_y_hi,
        salt,
        5,
        dst,
    )
    builder.move_to(dst)
    builder.add_delta(4)


def emit_select_runtime_height(
    builder: BFBuilder,
    x: int,
    y: int,
    corner_nw: int,
    corner_ne: int,
    corner_sw: int,
    corner_se: int,
    dst: int,
) -> None:
    weight_nw, weight_ne, weight_sw, weight_se = runtime_height_weights(x, y)
    with builder.reserve(4) as (scaled_height, scale_tmp, scale_restore, divisor_counter):
        builder.clear_cell(scaled_height)
        add_cell_scaled(builder, corner_nw, scaled_height, weight_nw, scale_tmp, scale_restore)
        add_cell_scaled(builder, corner_ne, scaled_height, weight_ne, scale_tmp, scale_restore)
        add_cell_scaled(builder, corner_sw, scaled_height, weight_sw, scale_tmp, scale_restore)
        add_cell_scaled(builder, corner_se, scaled_height, weight_se, scale_tmp, scale_restore)
        builder.move_to(scaled_height)
        builder.add_delta(HEIGHT_BLEND_TOTAL // 2)
        emit_divide_cell_by_const(builder, scaled_height, dst, HEIGHT_BLEND_TOTAL, divisor_counter)
    builder.move_to(dst)
    builder.add_delta(LOCAL_HEIGHT_OFFSETS[y][x])


def emit_select_runtime_top_block(
    builder: BFBuilder,
    height_cell: int,
    detail_hash: int,
    dst: int,
) -> None:
    builder.set_cell(dst, GRASS)
    for height in range(2, 4):
        builder.if_equal_const(height_cell, height, lambda: builder.set_cell(dst, SAND))
    builder.if_equal_const(
        height_cell,
        4,
        lambda: builder.if_equal_const(detail_hash, 0, lambda: builder.set_cell(dst, SAND)),
    )
    for height in range(9, 11):
        builder.if_equal_const(height_cell, height, lambda: builder.set_cell(dst, STONE))


def emit_write_runtime_subsurface(
    builder: BFBuilder,
    addr: int,
    top_block_cell: int,
) -> None:
    builder.set_cell(addr, STONE)
    builder.if_equal_const(top_block_cell, GRASS, lambda: builder.set_cell(addr, DIRT))
    builder.if_equal_const(
        top_block_cell,
        SAND,
        lambda: builder.copy_cell(top_block_cell, addr, INTERACT_TMP_C),
    )
    builder.if_equal_const(
        top_block_cell,
        GRAVEL,
        lambda: builder.copy_cell(top_block_cell, addr, INTERACT_TMP_C),
    )


def emit_write_runtime_column(
    builder: BFBuilder,
    x: int,
    y: int,
    height_cell: int,
    top_block_cell: int,
) -> None:
    for height in range(2, 11):
        def write_height(height_value: int = height) -> None:
            for z in range(DEPTH):
                addr = world_addr(x, y, z)
                if z < height_value - 1:
                    builder.set_cell(addr, STONE)
                elif z == height_value - 1:
                    emit_write_runtime_subsurface(builder, addr, top_block_cell)
                elif z == height_value:
                    builder.copy_cell(top_block_cell, addr, INTERACT_TMP_C)
                else:
                    builder.clear_cell(addr)

        builder.if_equal_const(height_cell, height, write_height)
    builder.copy_cell(height_cell, surface_height_cell(x, y), INTERACT_TMP_C)
    builder.copy_cell(top_block_cell, surface_block_cell(x, y), INTERACT_TMP_C)


def emit_generate_runtime_column(
    builder: BFBuilder,
    x: int,
    y: int,
    corner_nw: int,
    corner_ne: int,
    corner_sw: int,
    corner_se: int,
) -> None:
    with builder.reserve(3) as (column_height, top_block, detail_hash):
        emit_select_runtime_height(
            builder,
            x,
            y,
            corner_nw,
            corner_ne,
            corner_sw,
            corner_se,
            column_height,
        )
        emit_set_coord_hash(
            builder,
            REQUEST_CHUNK_X,
            REQUEST_CHUNK_X_HI,
            REQUEST_CHUNK_Y,
            REQUEST_CHUNK_Y_HI,
            41 + x * 17 + y * 11,
            5,
            detail_hash,
        )
        emit_select_runtime_top_block(builder, column_height, detail_hash, top_block)
        emit_write_runtime_column(builder, x, y, column_height, top_block)


def emit_generate_runtime_terrain(
    builder: BFBuilder,
    corner_nw: int,
    corner_ne: int,
    corner_sw: int,
    corner_se: int,
) -> None:
    for y in range(HEIGHT):
        for x in range(WIDTH):
            emit_generate_runtime_column(
                builder,
                x,
                y,
                corner_nw,
                corner_ne,
                corner_sw,
                corner_se,
            )


def emit_place_runtime_tree_shape(
    builder: BFBuilder,
    x: int,
    y: int,
    surface_z: int,
    trunk_height: int,
) -> None:
    top_z = surface_z + trunk_height
    for z in range(surface_z + 1, min(top_z + 1, DEPTH)):
        builder.set_cell(world_addr(x, y, z), LOG)

    for offset_z in (0, 1):
        layer_z = top_z + offset_z
        if layer_z >= DEPTH:
            continue
        for offset_y in (-1, 0, 1):
            for offset_x in (-1, 0, 1):
                if offset_z == 1 and abs(offset_x) + abs(offset_y) > 1:
                    continue
                if offset_x == 0 and offset_y == 0:
                    continue
                target_x = x + offset_x
                target_y = y + offset_y
                if 0 <= target_x < WIDTH and 0 <= target_y < HEIGHT:
                    if_equal_const_with(
                        builder,
                        world_addr(target_x, target_y, layer_z),
                        AIR,
                        INTERACT_FLAG_A,
                        INTERACT_TMP_A,
                        INTERACT_RESTORE_A,
                        lambda target_x=target_x, target_y=target_y, layer_z=layer_z: builder.set_cell(
                            world_addr(target_x, target_y, layer_z),
                            LEAVES,
                        ),
                    )

    if top_z + 2 < DEPTH:
        if_equal_const_with(
            builder,
            world_addr(x, y, top_z + 2),
            AIR,
            INTERACT_FLAG_A,
            INTERACT_TMP_A,
            INTERACT_RESTORE_A,
            lambda: builder.set_cell(world_addr(x, y, top_z + 2), LEAVES),
        )


def emit_generate_runtime_trees(builder: BFBuilder) -> None:
    for candidate_index, (x, y) in enumerate(TREE_CANDIDATE_POSITIONS):
        with builder.reserve(1) as (tree_hash,):
            emit_set_coord_hash(
                builder,
                REQUEST_CHUNK_X,
                REQUEST_CHUNK_X_HI,
                REQUEST_CHUNK_Y,
                REQUEST_CHUNK_Y_HI,
                97 + x * 19 + y * 23,
                5,
                tree_hash,
            )
            builder.if_equal_const(
                tree_hash,
                0,
                lambda x=x, y=y: builder.if_equal_const(
                    surface_block_cell(x, y),
                    GRASS,
                    lambda x=x, y=y: (
                        builder.if_equal_const(
                            surface_height_cell(x, y),
                            4,
                            lambda x=x, y=y: emit_place_runtime_tree_shape(
                                builder,
                                x,
                                y,
                                4,
                                3 if candidate_index % 2 == 0 else 4,
                            ),
                        ),
                        builder.if_equal_const(
                            surface_height_cell(x, y),
                            5,
                            lambda x=x, y=y: emit_place_runtime_tree_shape(
                                builder,
                                x,
                                y,
                                5,
                                3 if candidate_index % 2 == 0 else 4,
                            ),
                        ),
                        builder.if_equal_const(
                            surface_height_cell(x, y),
                            6,
                            lambda x=x, y=y: emit_place_runtime_tree_shape(
                                builder,
                                x,
                                y,
                                6,
                                3 if candidate_index % 2 == 0 else 4,
                            ),
                        ),
                        builder.if_equal_const(
                            surface_height_cell(x, y),
                            7,
                            lambda x=x, y=y: emit_place_runtime_tree_shape(
                                builder,
                                x,
                                y,
                                7,
                                3 if candidate_index % 2 == 0 else 4,
                            ),
                        ),
                        builder.if_equal_const(
                            surface_height_cell(x, y),
                            8,
                            lambda x=x, y=y: emit_place_runtime_tree_shape(
                                builder,
                                x,
                                y,
                                8,
                                3 if candidate_index % 2 == 0 else 4,
                            ),
                        ),
                    ),
                ),
            )


def set_mob_slot_from_surface(
    builder: BFBuilder,
    slot_index: int,
    mob_kind: int,
    x: int,
    y: int,
    direction: int,
) -> None:
    z_addr = mob_slot_addr(slot_index, MOB_Z_OFFSET)
    builder.set_cell(mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET), 1)
    builder.set_cell(mob_slot_addr(slot_index, MOB_KIND_OFFSET), mob_kind)
    builder.set_cell(mob_slot_addr(slot_index, MOB_X_OFFSET), x)
    builder.set_cell(mob_slot_addr(slot_index, MOB_Y_OFFSET), y)
    builder.copy_cell(surface_height_cell(x, y), z_addr, INTERACT_TMP_C)
    if_not_equal_const_with(
        builder,
        surface_height_cell(x, y),
        DEPTH - 1,
        INTERACT_TMP_A,
        INTERACT_RESTORE_A,
        lambda: increment_cell(builder, z_addr),
    )
    builder.set_cell(mob_slot_addr(slot_index, MOB_DIR_OFFSET), direction)
    builder.clear_cell(mob_slot_addr(slot_index, MOB_TIMER_OFFSET))
    builder.clear_cell(mob_slot_addr(slot_index, MOB_GAIT_OFFSET))
    builder.set_cell(mob_slot_addr(slot_index, MOB_HP_OFFSET), MOB_INITIAL_HP[mob_kind])


def emit_seed_runtime_chunk_mobs(builder: BFBuilder) -> None:
    clear_all_mob_slots(builder)
    for slot_index in range(MOB_SLOT_COUNT):
        with builder.reserve(1) as (mob_hash,):
            emit_set_coord_hash(
                builder,
                REQUEST_CHUNK_X,
                REQUEST_CHUNK_X_HI,
                REQUEST_CHUNK_Y,
                REQUEST_CHUNK_Y_HI,
                141 + slot_index * 53,
                len(MOB_CANDIDATE_POSITIONS),
                mob_hash,
            )
            for candidate_index, (x, y) in enumerate(MOB_CANDIDATE_POSITIONS):
                def seed_candidate(
                    slot_index: int = slot_index,
                    x: int = x,
                    y: int = y,
                    candidate_index: int = candidate_index,
                ) -> None:
                    for block_id in GROUND_SURFACE_BLOCKS:
                        builder.if_equal_const(
                            surface_block_cell(x, y),
                            block_id,
                            lambda slot_index=slot_index, x=x, y=y, candidate_index=candidate_index: set_mob_slot_from_surface(
                                builder,
                                slot_index,
                                MOB_KIND_SHEEP if candidate_index % 2 == 0 else MOB_KIND_COW,
                                x,
                                y,
                                (
                                    MOB_DIR_EAST
                                    if slot_index % 4 == 0
                                    else MOB_DIR_SOUTH
                                    if slot_index % 4 == 1
                                    else MOB_DIR_WEST
                                    if slot_index % 4 == 2
                                    else MOB_DIR_NORTH
                                ),
                            ),
                        )

                builder.if_equal_const(mob_hash, candidate_index, seed_candidate)


def load_runtime_chunk_pattern(builder: BFBuilder, pattern_index: int) -> None:
    blocks = RUNTIME_CHUNK_PATTERNS[pattern_index]
    for index, block_id in enumerate(blocks):
        builder.set_cell(WORLD_START + index, block_id)
    init_surface_map(builder, blocks)


def emit_generate_runtime_chunk(builder: BFBuilder) -> None:
    with builder.reserve(8) as (
        east_x_lo,
        east_x_hi,
        south_y_lo,
        south_y_hi,
        corner_nw,
        corner_ne,
        corner_sw,
        corner_se,
    ):
        copy_chunk_component_plus_one(
            builder,
            REQUEST_CHUNK_X,
            REQUEST_CHUNK_X_HI,
            east_x_lo,
            east_x_hi,
            INTERACT_TMP_C,
            INTERACT_RESTORE_C,
        )
        copy_chunk_component_plus_one(
            builder,
            REQUEST_CHUNK_Y,
            REQUEST_CHUNK_Y_HI,
            south_y_lo,
            south_y_hi,
            INTERACT_TMP_C,
            INTERACT_RESTORE_C,
        )
        emit_compute_runtime_corner_height(
            builder,
            REQUEST_CHUNK_X,
            REQUEST_CHUNK_X_HI,
            REQUEST_CHUNK_Y,
            REQUEST_CHUNK_Y_HI,
            37,
            corner_nw,
        )
        emit_compute_runtime_corner_height(
            builder,
            east_x_lo,
            east_x_hi,
            REQUEST_CHUNK_Y,
            REQUEST_CHUNK_Y_HI,
            37,
            corner_ne,
        )
        emit_compute_runtime_corner_height(
            builder,
            REQUEST_CHUNK_X,
            REQUEST_CHUNK_X_HI,
            south_y_lo,
            south_y_hi,
            37,
            corner_sw,
        )
        emit_compute_runtime_corner_height(
            builder,
            east_x_lo,
            east_x_hi,
            south_y_lo,
            south_y_hi,
            37,
            corner_se,
        )
        emit_generate_runtime_terrain(builder, corner_nw, corner_ne, corner_sw, corner_se)
        emit_generate_runtime_trees(builder)
        clear_all_drop_slots(builder)
        emit_seed_runtime_chunk_mobs(builder)
        builder.copy_cell(REQUEST_CHUNK_X, CURRENT_CHUNK_X, INTERACT_TMP_C)
        builder.copy_cell(REQUEST_CHUNK_Y, CURRENT_CHUNK_Y, INTERACT_TMP_C)
        builder.copy_cell(REQUEST_CHUNK_X_HI, CURRENT_CHUNK_X_HI, INTERACT_TMP_C)
        builder.copy_cell(REQUEST_CHUNK_Y_HI, CURRENT_CHUNK_Y_HI, INTERACT_TMP_C)


def init_materials(builder: BFBuilder) -> None:
    for block_id in range(BLOCK_COUNT):
        top, side, bottom = BLOCK_FACE_MATERIALS[block_id]
        builder.set_cell(material_cell(block_id, FACE_TOP), top)
        builder.set_cell(material_cell(block_id, FACE_SIDE), side)
        builder.set_cell(material_cell(block_id, FACE_BOTTOM), bottom)


def init_mob_render_defs(builder: BFBuilder) -> None:
    for mob_kind, render_def in MOB_RENDER_DEFS.items():
        builder.set_cell(
            mob_kind_addr(mob_kind) + MOB_KIND_PART_COUNT_OFFSET,
            int(render_def["part_count"]),
        )
        palettes = render_def["palettes"]
        for palette_index in range(MOB_PALETTE_COUNT):
            red, green, blue = palettes[palette_index]
            builder.set_cell(mob_palette_cell(mob_kind, palette_index, 0), red)
            builder.set_cell(mob_palette_cell(mob_kind, palette_index, 1), green)
            builder.set_cell(mob_palette_cell(mob_kind, palette_index, 2), blue)

        parts = render_def["parts"]
        for part_index in range(MOB_PART_COUNT):
            palette_slot, anim_group, min_x, min_y, min_z, max_x, max_y, max_z = parts[part_index]
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_PALETTE_OFFSET),
                palette_slot,
            )
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_ANIM_OFFSET),
                anim_group,
            )
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_MIN_X_OFFSET),
                min_x,
            )
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_MIN_Y_OFFSET),
                min_y,
            )
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_MIN_Z_OFFSET),
                min_z,
            )
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_MAX_X_OFFSET),
                max_x,
            )
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_MAX_Y_OFFSET),
                max_y,
            )
            builder.set_cell(
                mob_part_cell(mob_kind, part_index, MOB_PART_MAX_Z_OFFSET),
                max_z,
            )


def emit_refresh_surface_column(builder: BFBuilder, x: int, y: int) -> None:
    builder.clear_cell(INTERACT_FLAG_A)
    builder.clear_cell(surface_height_cell(x, y))
    builder.clear_cell(surface_block_cell(x, y))
    for z in reversed(range(DEPTH)):
        if_equal_const_with(
            builder,
            INTERACT_FLAG_A,
            0,
            INTERACT_FLAG_B,
            INTERACT_TMP_B,
            INTERACT_RESTORE_B,
            lambda z_value=z: if_not_equal_const_with(
                builder,
                world_addr(x, y, z_value),
                AIR,
                INTERACT_TMP_A,
                INTERACT_RESTORE_A,
                lambda z_value=z_value: (
                    builder.set_cell(INTERACT_FLAG_A, 1),
                    builder.set_cell(surface_height_cell(x, y), z_value),
                    builder.copy_cell(world_addr(x, y, z_value), surface_block_cell(x, y), INTERACT_TMP_C),
                ),
            ),
        )


def emit_refresh_surface_map(builder: BFBuilder) -> None:
    for y in range(HEIGHT):
        for x in range(WIDTH):
            emit_refresh_surface_column(builder, x, y)


def clear_framebuffer(builder: BFBuilder) -> None:
    for offset in range(FRAMEBUFFER_SIZE):
        builder.clear_cell(FRAMEBUFFER_START + offset)


def set_frame_pixel(builder: BFBuilder, x: int, y: int, rgb: tuple[int, int, int]) -> None:
    builder.set_cell(framebuffer_addr(x, y, 0), rgb[0])
    builder.set_cell(framebuffer_addr(x, y, 1), rgb[1])
    builder.set_cell(framebuffer_addr(x, y, 2), rgb[2])


def emit_set_block_pixel_color(
    builder: BFBuilder,
    x: int,
    y: int,
    pixel_block: int,
    shadowed: int,
) -> None:
    for phase in (
        DAY_PHASE_DAY,
        DAY_PHASE_DUSK,
        DAY_PHASE_NIGHT,
        DAY_PHASE_DAWN,
    ):
        def apply_phase_colors(phase_value: int = phase) -> None:
            builder.if_equal_const(
                pixel_block,
                AIR,
                lambda phase_value=phase_value: set_frame_pixel(builder, x, y, phase_sky_color(phase_value)),
            )
            for block_id in BLOCK_COLORS:
                builder.if_equal_const(
                    pixel_block,
                    block_id,
                    lambda block_id=block_id, phase_value=phase_value: (
                        builder.if_equal_const(
                            shadowed,
                            1,
                            lambda block_id=block_id, phase_value=phase_value: set_frame_pixel(
                                builder,
                                x,
                                y,
                                phase_block_color(block_id, phase_value, True),
                            ),
                        ),
                        builder.if_equal_const(
                            shadowed,
                            0,
                            lambda block_id=block_id, phase_value=phase_value: set_frame_pixel(
                                builder,
                                x,
                                y,
                                phase_block_color(block_id, phase_value, False),
                            ),
                        ),
                    ),
                )

        builder.if_equal_const(DAY_PHASE, phase, apply_phase_colors)


def emit_overlay_mob_pixel(builder: BFBuilder, x: int, y: int) -> None:
    for slot_index in range(MOB_SLOT_COUNT):
        active_addr = mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET)
        x_addr = mob_slot_addr(slot_index, MOB_X_OFFSET)
        y_addr = mob_slot_addr(slot_index, MOB_Y_OFFSET)
        kind_addr = mob_slot_addr(slot_index, MOB_KIND_OFFSET)

        builder.if_nonzero_cell(
            active_addr,
            lambda x_addr=x_addr, y_addr=y_addr, kind_addr=kind_addr: builder.if_equal_const(
                x_addr,
                x,
                lambda y_addr=y_addr, kind_addr=kind_addr: builder.if_equal_const(
                    y_addr,
                    y,
                    lambda kind_addr=kind_addr: (
                        builder.if_equal_const(
                            DAY_PHASE,
                            DAY_PHASE_DAY,
                            lambda: (
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_SHEEP,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_SHEEP, DAY_PHASE_DAY)),
                                ),
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_COW,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_COW, DAY_PHASE_DAY)),
                                ),
                            ),
                        ),
                        builder.if_equal_const(
                            DAY_PHASE,
                            DAY_PHASE_DUSK,
                            lambda: (
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_SHEEP,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_SHEEP, DAY_PHASE_DUSK)),
                                ),
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_COW,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_COW, DAY_PHASE_DUSK)),
                                ),
                            ),
                        ),
                        builder.if_equal_const(
                            DAY_PHASE,
                            DAY_PHASE_NIGHT,
                            lambda: (
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_SHEEP,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_SHEEP, DAY_PHASE_NIGHT)),
                                ),
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_COW,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_COW, DAY_PHASE_NIGHT)),
                                ),
                            ),
                        ),
                        builder.if_equal_const(
                            DAY_PHASE,
                            DAY_PHASE_DAWN,
                            lambda: (
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_SHEEP,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_SHEEP, DAY_PHASE_DAWN)),
                                ),
                                builder.if_equal_const(
                                    kind_addr,
                                    MOB_KIND_COW,
                                    lambda: set_frame_pixel(builder, x, y, phase_mob_color(MOB_KIND_COW, DAY_PHASE_DAWN)),
                                ),
                            ),
                        ),
                    ),
                ),
            ),
        )


def emit_render_pixel(builder: BFBuilder, x: int, y: int) -> None:
    with builder.reserve(4) as (pixel_block, pixel_height, shadowed, tmp):
        builder.copy_cell(surface_block_cell(x, y), pixel_block, tmp)
        builder.copy_cell(surface_height_cell(x, y), pixel_height, tmp)
        builder.clear_cell(shadowed)
        for z in range(DEPTH):
            def apply_shadow(z_value: int = z) -> None:
                if y > 0:
                    for neighbor_z in range(z_value + 1, DEPTH):
                        builder.if_equal_const(
                            surface_height_cell(x, y - 1),
                            neighbor_z,
                            lambda: builder.set_cell(shadowed, 1),
                        )
                if x > 0:
                    for neighbor_z in range(z_value + 1, DEPTH):
                        builder.if_equal_const(
                            surface_height_cell(x - 1, y),
                            neighbor_z,
                            lambda: builder.set_cell(shadowed, 1),
                        )

            builder.if_equal_const(pixel_height, z, apply_shadow)

        emit_set_block_pixel_color(builder, x, y, pixel_block, shadowed)
        emit_overlay_mob_pixel(builder, x, y)


def emit_render_frame(builder: BFBuilder) -> None:
    clear_framebuffer(builder)
    for y in range(HEIGHT):
        for x in range(WIDTH):
            emit_render_pixel(builder, x, y)


def emit_render_if_requested(builder: BFBuilder) -> None:
    builder.if_nonzero_cell(RENDER_REQUEST, lambda: builder.clear_cell(RENDER_REQUEST))


def init_scalars(builder: BFBuilder) -> None:
    spawn_chunk_x_lo, spawn_chunk_x_hi = chunk_component_bytes(SPAWN_CHUNK_X)
    spawn_chunk_y_lo, spawn_chunk_y_hi = chunk_component_bytes(SPAWN_CHUNK_Y)
    builder.set_cell(RUNNING, 1)
    builder.set_cell(SELECTED, INITIAL_SELECTED)
    builder.set_cell(CURRENT_CHUNK_X, spawn_chunk_x_lo)
    builder.set_cell(CURRENT_CHUNK_Y, spawn_chunk_y_lo)
    builder.set_cell(REQUEST_CHUNK_X, spawn_chunk_x_lo)
    builder.set_cell(REQUEST_CHUNK_Y, spawn_chunk_y_lo)
    builder.set_cell(CURRENT_CHUNK_X_HI, spawn_chunk_x_hi)
    builder.set_cell(CURRENT_CHUNK_Y_HI, spawn_chunk_y_hi)
    builder.set_cell(REQUEST_CHUNK_X_HI, spawn_chunk_x_hi)
    builder.set_cell(REQUEST_CHUNK_Y_HI, spawn_chunk_y_hi)
    for block_id, amount in enumerate(INITIAL_INVENTORY_COUNTS):
        builder.set_cell(inventory_cell(block_id), amount)
    builder.clear_cell(ACTION)
    builder.clear_cell(ACTION_X)
    builder.clear_cell(ACTION_Y)
    builder.clear_cell(ACTION_Z)
    builder.clear_cell(DIRTY)
    builder.clear_cell(TICK_DONE)
    builder.clear_cell(REQUEST_BLOCK)
    builder.clear_cell(LAST_RESULT)
    builder.set_cell(PLAYER_X, SPAWN_LOCAL_X)
    builder.set_cell(PLAYER_Y, SPAWN_LOCAL_Y)
    builder.set_cell(PLAYER_Z, SPAWN_PLAYER_Z)
    builder.clear_cell(RENDER_MODE)
    builder.clear_cell(RENDER_REQUEST)
    builder.clear_cell(DAY_PHASE)
    builder.clear_cell(DAY_TICK)
    builder.clear_cell(DAY_SUBTICK)
    builder.clear_cell(INPUT_FORWARD)
    builder.clear_cell(INPUT_BACK)
    builder.clear_cell(INPUT_LEFT)
    builder.clear_cell(INPUT_RIGHT)
    builder.clear_cell(INPUT_JUMP)
    builder.clear_cell(INPUT_SPRINT)
    builder.clear_cell(INPUT_ATTACK)
    builder.clear_cell(VIEW_DIR)
    builder.set_cell(PLAYER_GROUNDED, 1)
    builder.clear_cell(PLAYER_JUMP_LOCK)
    builder.clear_cell(PLAYER_JUMP_REMAINING)
    builder.clear_cell(PLAYER_MOVE_TIMER)
    builder.clear_cell(PLAYER_VERTICAL_TIMER)
    builder.clear_cell(MOVE_INTENT)
    builder.clear_cell(PENDING_DROP_ACTIVE)
    builder.clear_cell(PENDING_DROP_BLOCK)
    builder.clear_cell(PENDING_DROP_X)
    builder.clear_cell(PENDING_DROP_Y)
    builder.clear_cell(PENDING_DROP_Z)
    builder.set_cell(AMBIENT_LEVEL, AMBIENT_LEVEL_DAY)
    clear_all_drop_slots(builder)
    clear_all_mob_slots(builder)
    init_materials(builder)
    init_mob_render_defs(builder)
    clear_framebuffer(builder)


def load_chunk_into_active_world(builder: BFBuilder) -> None:
    emit_generate_runtime_chunk(builder)


def init_world(builder: BFBuilder) -> None:
    load_chunk_into_active_world(builder)
    copy_standing_height_to(builder, SPAWN_LOCAL_X, SPAWN_LOCAL_Y, PLAYER_Z)
    builder.set_cell(PLAYER_GROUNDED, 1)


def mark_world_change(builder: BFBuilder, result: int) -> None:
    builder.set_cell(DIRTY, 1)
    builder.set_cell(LAST_RESULT, result)


def credit_inventory(builder: BFBuilder, block_id: int) -> None:
    increment_cell(builder, inventory_cell(block_id))


def set_drop_slot(builder: BFBuilder, slot_index: int, block_id: int, x: int, y: int, z: int) -> None:
    builder.set_cell(drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET), 1)
    builder.set_cell(drop_slot_addr(slot_index, DROP_BLOCK_OFFSET), block_id)
    builder.set_cell(drop_slot_addr(slot_index, DROP_X_OFFSET), x)
    builder.set_cell(drop_slot_addr(slot_index, DROP_Y_OFFSET), y)
    builder.set_cell(drop_slot_addr(slot_index, DROP_Z_OFFSET), z)
    builder.clear_cell(drop_slot_addr(slot_index, DROP_AGE_OFFSET))


def spawn_drop_or_credit(
    builder: BFBuilder,
    block_id: int,
    x: int,
    y: int,
    z: int,
) -> None:
    with builder.reserve(1) as (spawned,):
        builder.clear_cell(spawned)

        for slot_index in range(DROP_SLOT_COUNT):
            def try_fill_slot(slot_index: int = slot_index) -> None:
                builder.if_equal_const(
                    drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET),
                    0,
                    lambda slot_index=slot_index: (
                        set_drop_slot(builder, slot_index, block_id, x, y, z),
                        builder.set_cell(spawned, 1),
                    ),
                )

            builder.if_equal_const(spawned, 0, try_fill_slot)

        builder.if_equal_const(spawned, 0, lambda: credit_inventory(builder, block_id))


def set_drop_slot_from_block_cell(
    builder: BFBuilder,
    slot_index: int,
    block_cell: int,
    x: int,
    y: int,
    z: int,
) -> None:
    with builder.reserve(1) as (tmp,):
        builder.set_cell(drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET), 1)
        builder.copy_cell(block_cell, drop_slot_addr(slot_index, DROP_BLOCK_OFFSET), tmp)
        builder.set_cell(drop_slot_addr(slot_index, DROP_X_OFFSET), x)
        builder.set_cell(drop_slot_addr(slot_index, DROP_Y_OFFSET), y)
        builder.set_cell(drop_slot_addr(slot_index, DROP_Z_OFFSET), z)
        builder.clear_cell(drop_slot_addr(slot_index, DROP_AGE_OFFSET))


def clear_pending_drop(builder: BFBuilder) -> None:
    builder.clear_cell(PENDING_DROP_ACTIVE)
    builder.clear_cell(PENDING_DROP_BLOCK)
    builder.clear_cell(PENDING_DROP_X)
    builder.clear_cell(PENDING_DROP_Y)
    builder.clear_cell(PENDING_DROP_Z)


def queue_surface_drop(builder: BFBuilder, x: int, y: int, z: int) -> None:
    builder.set_cell(PENDING_DROP_ACTIVE, 1)
    builder.copy_cell(surface_block_cell(x, y), PENDING_DROP_BLOCK, INTERACT_TMP_C)
    builder.set_cell(PENDING_DROP_X, x)
    builder.set_cell(PENDING_DROP_Y, y)
    builder.set_cell(PENDING_DROP_Z, z)


def set_drop_slot_from_cells(
    builder: BFBuilder,
    slot_index: int,
    block_cell: int,
    x_cell: int,
    y_cell: int,
    z_cell: int,
) -> None:
    with builder.reserve(1) as (tmp,):
        builder.set_cell(drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET), 1)
        builder.copy_cell(block_cell, drop_slot_addr(slot_index, DROP_BLOCK_OFFSET), tmp)
        builder.copy_cell(x_cell, drop_slot_addr(slot_index, DROP_X_OFFSET), tmp)
        builder.copy_cell(y_cell, drop_slot_addr(slot_index, DROP_Y_OFFSET), tmp)
        builder.copy_cell(z_cell, drop_slot_addr(slot_index, DROP_Z_OFFSET), tmp)
        builder.clear_cell(drop_slot_addr(slot_index, DROP_AGE_OFFSET))


def credit_inventory_from_cell(builder: BFBuilder, block_cell: int) -> None:
    for block_id in PLACEABLE_BLOCKS:
        builder.if_equal_const(
            block_cell,
            block_id,
            lambda block_id=block_id: credit_inventory(builder, block_id),
        )


def emit_process_pending_drop(builder: BFBuilder) -> None:
    with builder.reserve(1) as (spawned,):
        def process_pending() -> None:
            builder.clear_cell(spawned)
            for slot_index in range(DROP_SLOT_COUNT):
                def try_fill_slot(slot_index: int = slot_index) -> None:
                    builder.if_equal_const(
                        drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET),
                        0,
                        lambda slot_index=slot_index: (
                            set_drop_slot_from_cells(
                                builder,
                                slot_index,
                                PENDING_DROP_BLOCK,
                                PENDING_DROP_X,
                                PENDING_DROP_Y,
                                PENDING_DROP_Z,
                            ),
                            builder.set_cell(spawned, 1),
                        ),
                    )

                builder.if_equal_const(spawned, 0, try_fill_slot)

            builder.if_equal_const(
                spawned,
                0,
                lambda: credit_inventory_from_cell(builder, PENDING_DROP_BLOCK),
            )
            clear_pending_drop(builder)

        builder.if_nonzero_cell(PENDING_DROP_ACTIVE, process_pending)


def with_target_cell(builder: BFBuilder, body: Callable[[int, int, int, int], None]) -> None:
    for z in range(DEPTH):
        def emit_y_cases(z_value: int = z) -> None:
            for y in range(HEIGHT):
                def emit_x_cases(y_value: int = y) -> None:
                    for x in range(WIDTH):
                        builder.if_equal_const(
                            ACTION_X,
                            x,
                            lambda x_value=x, y_value=y_value, z_value=z_value: body(
                                world_addr(x_value, y_value, z_value),
                                x_value,
                                y_value,
                                z_value,
                            ),
                        )

                builder.if_equal_const(ACTION_Y, y, emit_x_cases)

        builder.if_equal_const(ACTION_Z, z, emit_y_cases)


def emit_break_target(builder: BFBuilder) -> None:
    def break_column(x: int, y: int) -> None:
        block_cell = surface_block_cell(x, y)
        height_cell = surface_height_cell(x, y)

        def break_surface() -> None:
            for z in range(DEPTH):
                if_equal_const_with(
                    builder,
                    height_cell,
                    z,
                    INTERACT_FLAG_B,
                    INTERACT_TMP_B,
                    INTERACT_RESTORE_B,
                    lambda z_value=z: (
                        queue_surface_drop(builder, x, y, z_value),
                        builder.set_cell(world_addr(x, y, z_value), AIR),
                        builder.set_cell(surface_height_cell(x, y), max(z_value - 1, 0)),
                        builder.clear_cell(surface_block_cell(x, y))
                        if z_value == 0
                        else builder.copy_cell(
                            world_addr(x, y, z_value - 1),
                            surface_block_cell(x, y),
                            INTERACT_TMP_C,
                        ),
                        mark_world_change(builder, RESULT_BREAK),
                    ),
                )

        if_not_equal_const_with(
            builder,
            block_cell,
            AIR,
            INTERACT_TMP_A,
            INTERACT_RESTORE_A,
            break_surface,
        )

    with_xy_cells(builder, ACTION_X, ACTION_Y, break_column)


def emit_place_target(builder: BFBuilder) -> None:
    def try_place(addr: int, x: int, y: int, z: int) -> None:
        def perform_place() -> None:
            builder.copy_cell(SELECTED, addr, INTERACT_TMP_C)
            emit_decrement_selected_inventory(builder)
            builder.set_cell(surface_height_cell(x, y), z)
            builder.copy_cell(SELECTED, surface_block_cell(x, y), INTERACT_TMP_C)
            mark_world_change(builder, RESULT_PLACE)

        if_equal_const_with(
            builder,
            addr,
            AIR,
            INTERACT_FLAG_A,
            INTERACT_TMP_A,
            INTERACT_RESTORE_A,
            perform_place,
        )

    with_target_cell(builder, try_place)


def emit_select_request(builder: BFBuilder) -> None:
    for block_id in PLACEABLE_BLOCKS:
        def apply_select(block_id: int = block_id) -> None:
            builder.set_cell(SELECTED, block_id)
            builder.set_cell(LAST_RESULT, RESULT_SELECT)

        builder.if_equal_const(REQUEST_BLOCK, block_id, apply_select)


def emit_quit(builder: BFBuilder) -> None:
    builder.clear_cell(RUNNING)
    builder.set_cell(LAST_RESULT, RESULT_QUIT)


def emit_load_chunk(builder: BFBuilder) -> None:
    load_chunk_into_active_world(builder)
    mark_world_change(builder, RESULT_LOAD_CHUNK)


def emit_update_day_cycle(builder: BFBuilder) -> None:
    increment_cell(builder, DAY_SUBTICK)
    builder.if_equal_const(
        DAY_SUBTICK,
        DAY_SUBTICK_DIVISOR,
        lambda: (
            builder.clear_cell(DAY_SUBTICK),
            increment_cell(builder, DAY_TICK),
            builder.if_equal_const(
                DAY_PHASE,
                DAY_PHASE_DAY,
                lambda: builder.if_equal_const(
                    DAY_TICK,
                    DAY_LENGTH_TICKS,
                    lambda: (
                        builder.set_cell(DAY_PHASE, DAY_PHASE_DUSK),
                        builder.clear_cell(DAY_TICK),
                        builder.set_cell(AMBIENT_LEVEL, AMBIENT_LEVEL_DIM),
                    ),
                ),
            ),
            builder.if_equal_const(
                DAY_PHASE,
                DAY_PHASE_DUSK,
                lambda: (
                    builder.if_equal_const(
                        DAY_TICK,
                        DAY_TRANSITION_HALF_TICKS,
                        lambda: builder.set_cell(AMBIENT_LEVEL, AMBIENT_LEVEL_DARK),
                    ),
                    builder.if_equal_const(
                        DAY_TICK,
                        DAY_TRANSITION_TICKS,
                        lambda: (
                            builder.set_cell(DAY_PHASE, DAY_PHASE_NIGHT),
                            builder.clear_cell(DAY_TICK),
                            builder.set_cell(AMBIENT_LEVEL, AMBIENT_LEVEL_NIGHT),
                        ),
                    ),
                ),
            ),
            builder.if_equal_const(
                DAY_PHASE,
                DAY_PHASE_NIGHT,
                lambda: builder.if_equal_const(
                    DAY_TICK,
                    DAY_LENGTH_TICKS,
                    lambda: (
                        builder.set_cell(DAY_PHASE, DAY_PHASE_DAWN),
                        builder.clear_cell(DAY_TICK),
                        builder.set_cell(AMBIENT_LEVEL, AMBIENT_LEVEL_DARK),
                    ),
                ),
            ),
            builder.if_equal_const(
                DAY_PHASE,
                DAY_PHASE_DAWN,
                lambda: (
                    builder.if_equal_const(
                        DAY_TICK,
                        DAY_TRANSITION_HALF_TICKS,
                        lambda: builder.set_cell(AMBIENT_LEVEL, AMBIENT_LEVEL_DIM),
                    ),
                    builder.if_equal_const(
                        DAY_TICK,
                        DAY_TRANSITION_TICKS,
                        lambda: (
                            builder.set_cell(DAY_PHASE, DAY_PHASE_DAY),
                            builder.clear_cell(DAY_TICK),
                            builder.set_cell(AMBIENT_LEVEL, AMBIENT_LEVEL_DAY),
                        ),
                    ),
                ),
            ),
        ),
    )


def with_xy_cells(
    builder: BFBuilder,
    x_cell: int,
    y_cell: int,
    body: Callable[[int, int], None],
) -> None:
    for y in range(HEIGHT):
        def emit_x_cases(y_value: int = y) -> None:
            for x in range(WIDTH):
                builder.if_equal_const(
                    x_cell,
                    x,
                    lambda x_value=x, y_value=y_value: body(x_value, y_value),
                )

        builder.if_equal_const(y_cell, y, emit_x_cases)


def emit_decrement_selected_inventory(builder: BFBuilder) -> None:
    for block_id in PLACEABLE_BLOCKS:
        builder.if_equal_const(
            SELECTED,
            block_id,
            lambda block_id=block_id: decrement_cell(
                builder,
                inventory_cell(block_id),
            ),
        )


def emit_if_selected_inventory_nonzero(
    builder: BFBuilder,
    body: Callable[[], None],
) -> None:
    for block_id in PLACEABLE_BLOCKS:
        builder.if_equal_const(
            SELECTED,
            block_id,
            lambda block_id=block_id: builder.if_nonzero_cell(
                inventory_cell(block_id),
                body,
            ),
        )


def emit_place_selected_at(
    builder: BFBuilder,
    addr: int,
    surface_block_addr: int | None = None,
) -> None:
    builder.copy_cell(SELECTED, addr, INTERACT_TMP_C)
    if surface_block_addr is not None:
        builder.copy_cell(SELECTED, surface_block_addr, INTERACT_TMP_C)
    emit_decrement_selected_inventory(builder)
    mark_world_change(builder, RESULT_PLACE)


def copy_standing_height_to(builder: BFBuilder, x: int, y: int, dst: int) -> None:
    builder.copy_cell(surface_height_cell(x, y), dst, INTERACT_TMP_C)
    if_not_equal_const_with(
        builder,
        surface_block_cell(x, y),
        AIR,
        INTERACT_TMP_B,
        INTERACT_RESTORE_B,
        lambda: if_not_equal_const_with(
            builder,
            surface_height_cell(x, y),
            DEPTH - 1,
            INTERACT_FLAG_A,
            INTERACT_RESTORE_A,
            lambda: increment_cell(builder, dst),
        ),
    )


def copy_support_height_below_to(
    builder: BFBuilder,
    x: int,
    y: int,
    z_cell: int,
    dst: int,
) -> None:
    builder.clear_cell(dst)
    for z in range(DEPTH):
        def scan_support(z_value: int = z) -> None:
            builder.clear_cell(INTERACT_FLAG_A)
            for below in reversed(range(z_value)):
                if_equal_const_with(
                    builder,
                    INTERACT_FLAG_A,
                    0,
                    INTERACT_FLAG_B,
                    INTERACT_TMP_B,
                    INTERACT_RESTORE_B,
                    lambda below=below: if_not_equal_const_with(
                        builder,
                        world_addr(x, y, below),
                        AIR,
                        INTERACT_TMP_A,
                        INTERACT_RESTORE_A,
                        lambda below=below: (
                            builder.set_cell(INTERACT_FLAG_A, 1),
                            builder.set_cell(dst, below + 1),
                        ),
                    ),
                )

        builder.if_equal_const(z_cell, z, scan_support)


def with_xyz_cells(
    builder: BFBuilder,
    x_cell: int,
    y_cell: int,
    z_cell: int,
    body: Callable[[int, int, int], None],
) -> None:
    for z in range(DEPTH):
        def emit_y_cases(z_value: int = z) -> None:
            for y in range(HEIGHT):
                def emit_x_cases(y_value: int = y, z_value: int = z_value) -> None:
                    for x in range(WIDTH):
                        builder.if_equal_const(
                            x_cell,
                            x,
                            lambda x_value=x, y_value=y_value, z_value=z_value: body(
                                x_value,
                                y_value,
                                z_value,
                            ),
                        )

                builder.if_equal_const(y_cell, y, emit_x_cases)

        builder.if_equal_const(z_cell, z, emit_y_cases)


def emit_apply_local_gravity(
    builder: BFBuilder,
    x_cell: int,
    y_cell: int,
    z_addr: int,
    grounded_addr: int | None = None,
) -> None:
    if grounded_addr is not None:
        builder.clear_cell(grounded_addr)

    def handle_position(x: int, y: int) -> None:
        copy_standing_height_to(builder, x, y, INTERACT_TMP_A)
        if grounded_addr is not None:
            if_equal_cells_with(
                builder,
                z_addr,
                INTERACT_TMP_A,
                INTERACT_FLAG_A,
                INTERACT_TMP_B,
                INTERACT_TMP_C,
                INTERACT_RESTORE_A,
                INTERACT_RESTORE_B,
                lambda: builder.set_cell(grounded_addr, 1),
            )
        if_not_equal_cells_with(
            builder,
            z_addr,
            INTERACT_TMP_A,
            INTERACT_FLAG_A,
            INTERACT_TMP_B,
            INTERACT_TMP_C,
            INTERACT_RESTORE_A,
            INTERACT_RESTORE_B,
            lambda: decrement_cell(builder, z_addr),
        )

    with_xy_cells(builder, x_cell, y_cell, handle_position)


def emit_apply_player_gravity(builder: BFBuilder) -> None:
    builder.clear_cell(PLAYER_GROUNDED)

    def handle_position(x: int, y: int) -> None:
        copy_standing_height_to(builder, x, y, INTERACT_TMP_A)

        def land_player() -> None:
            builder.set_cell(PLAYER_GROUNDED, 1)
            builder.clear_cell(PLAYER_JUMP_REMAINING)
            builder.clear_cell(PLAYER_VERTICAL_TIMER)

        def move_player_vertically() -> None:
            builder.clear_cell(PLAYER_GROUNDED)
            increment_cell(builder, PLAYER_VERTICAL_TIMER)
            builder.if_nonzero_cell(
                PLAYER_JUMP_REMAINING,
                lambda: builder.if_equal_const(
                    PLAYER_VERTICAL_TIMER,
                    PLAYER_JUMP_INTERVAL,
                    lambda: (
                        builder.clear_cell(PLAYER_VERTICAL_TIMER),
                        if_not_equal_const_with(
                            builder,
                            PLAYER_Z,
                            DEPTH - 1,
                            INTERACT_FLAG_A,
                            INTERACT_RESTORE_A,
                            lambda: increment_cell(builder, PLAYER_Z),
                        ),
                        decrement_cell(builder, PLAYER_JUMP_REMAINING),
                    ),
                ),
            )
            builder.if_equal_const(
                PLAYER_JUMP_REMAINING,
                0,
                lambda: builder.if_equal_const(
                    PLAYER_VERTICAL_TIMER,
                    PLAYER_FALL_INTERVAL,
                    lambda: (
                        builder.clear_cell(PLAYER_VERTICAL_TIMER),
                        decrement_cell(builder, PLAYER_Z),
                    ),
                ),
            )

        if_equal_cells_with(
            builder,
            PLAYER_Z,
            INTERACT_TMP_A,
            INTERACT_FLAG_A,
            INTERACT_TMP_B,
            INTERACT_TMP_C,
            INTERACT_RESTORE_A,
            INTERACT_RESTORE_B,
            land_player,
        )
        if_not_equal_cells_with(
            builder,
            PLAYER_Z,
            INTERACT_TMP_A,
            INTERACT_FLAG_A,
            INTERACT_TMP_B,
            INTERACT_TMP_C,
            INTERACT_RESTORE_A,
            INTERACT_RESTORE_B,
            move_player_vertically,
        )

    with_xy_cells(builder, PLAYER_X, PLAYER_Y, handle_position)


def emit_process_player_jump(builder: BFBuilder) -> None:
    builder.if_equal_const(INPUT_JUMP, 0, lambda: builder.clear_cell(PLAYER_JUMP_LOCK))

    def perform_jump() -> None:
        if_not_equal_const_with(
            builder,
            PLAYER_Z,
            DEPTH - 1,
            INTERACT_TMP_A,
            INTERACT_RESTORE_A,
            lambda: increment_cell(builder, PLAYER_Z),
        )
        if PLAYER_JUMP_HEIGHT > 1:
            builder.set_cell(PLAYER_JUMP_REMAINING, PLAYER_JUMP_HEIGHT - 1)
        else:
            builder.clear_cell(PLAYER_JUMP_REMAINING)
        builder.clear_cell(PLAYER_VERTICAL_TIMER)
        builder.clear_cell(PLAYER_GROUNDED)
        builder.set_cell(PLAYER_JUMP_LOCK, 1)

    builder.if_nonzero_cell(
        INPUT_JUMP,
        lambda: builder.if_equal_const(
            PLAYER_GROUNDED,
            1,
            lambda: builder.if_equal_const(PLAYER_JUMP_LOCK, 0, perform_jump),
        ),
    )


def emit_try_move_player_absolute(builder: BFBuilder, direction: int) -> None:
    if direction == MOB_DIR_EAST:
        increment_cell(builder, PLAYER_X)
    elif direction == MOB_DIR_SOUTH:
        increment_cell(builder, PLAYER_Y)
    elif direction == MOB_DIR_WEST:
        decrement_cell(builder, PLAYER_X)
    else:
        decrement_cell(builder, PLAYER_Y)


def emit_snap_player_to_surface_if_grounded(builder: BFBuilder) -> None:
    def snap_here(x: int, y: int) -> None:
        copy_standing_height_to(builder, x, y, PLAYER_Z)
        builder.set_cell(PLAYER_GROUNDED, 1)

    builder.if_equal_const(
        PLAYER_GROUNDED,
        1,
        lambda: with_xy_cells(builder, PLAYER_X, PLAYER_Y, snap_here),
    )


def emit_process_player_movement_intent(builder: BFBuilder) -> None:
    builder.if_equal_const(
        MOVE_INTENT,
        MOVE_INTENT_EAST,
        lambda: emit_try_move_player_absolute(builder, MOB_DIR_EAST),
    )
    builder.if_equal_const(
        MOVE_INTENT,
        MOVE_INTENT_SOUTH,
        lambda: emit_try_move_player_absolute(builder, MOB_DIR_SOUTH),
    )
    builder.if_equal_const(
        MOVE_INTENT,
        MOVE_INTENT_WEST,
        lambda: emit_try_move_player_absolute(builder, MOB_DIR_WEST),
    )
    builder.if_equal_const(
        MOVE_INTENT,
        MOVE_INTENT_NORTH,
        lambda: emit_try_move_player_absolute(builder, MOB_DIR_NORTH),
    )


def emit_damage_mob_slot(builder: BFBuilder, slot_index: int) -> None:
    hp_addr = mob_slot_addr(slot_index, MOB_HP_OFFSET)
    builder.if_equal_const(
        hp_addr,
        1,
        lambda slot_index=slot_index: (
            clear_mob_slot(builder, slot_index),
            builder.set_cell(LAST_RESULT, RESULT_ATTACK_KILL),
        ),
    )
    builder.if_not_equal_const(
        hp_addr,
        1,
        lambda: (
            decrement_cell(builder, hp_addr),
            builder.set_cell(LAST_RESULT, RESULT_ATTACK),
        ),
    )


def emit_attack_target(builder: BFBuilder, target_x: int, target_y: int, hit_addr: int) -> None:
    for slot_index in range(MOB_SLOT_COUNT):
        active_addr = mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET)
        x_addr = mob_slot_addr(slot_index, MOB_X_OFFSET)
        y_addr = mob_slot_addr(slot_index, MOB_Y_OFFSET)
        z_addr = mob_slot_addr(slot_index, MOB_Z_OFFSET)

        builder.if_equal_const(
            hit_addr,
            0,
            lambda slot_index=slot_index, active_addr=active_addr, x_addr=x_addr, y_addr=y_addr, z_addr=z_addr: builder.if_nonzero_cell(
                active_addr,
                lambda slot_index=slot_index, x_addr=x_addr, y_addr=y_addr, z_addr=z_addr: builder.if_equal_const(
                    x_addr,
                    target_x,
                    lambda slot_index=slot_index, y_addr=y_addr, z_addr=z_addr: builder.if_equal_const(
                        y_addr,
                        target_y,
                        lambda slot_index=slot_index, z_addr=z_addr: builder.if_equal_cells(
                            z_addr,
                            PLAYER_Z,
                            lambda slot_index=slot_index: (
                                builder.set_cell(hit_addr, 1),
                                emit_damage_mob_slot(builder, slot_index),
                            ),
                        ),
                    ),
                ),
            ),
        )


def emit_process_player_attack(builder: BFBuilder) -> None:
    with builder.reserve(5) as (target_x, target_y, restore_x, restore_y, hit):
        builder.clear_cell(hit)

        def perform_attack() -> None:
            builder.copy_cell(PLAYER_X, target_x, restore_x)
            builder.copy_cell(PLAYER_Y, target_y, restore_y)
            builder.if_equal_const(VIEW_DIR, MOB_DIR_EAST, lambda: increment_cell(builder, target_x))
            builder.if_equal_const(VIEW_DIR, MOB_DIR_SOUTH, lambda: increment_cell(builder, target_y))
            builder.if_equal_const(VIEW_DIR, MOB_DIR_WEST, lambda: decrement_cell(builder, target_x))
            builder.if_equal_const(VIEW_DIR, MOB_DIR_NORTH, lambda: decrement_cell(builder, target_y))

            for slot_index in range(MOB_SLOT_COUNT):
                active_addr = mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET)
                x_addr = mob_slot_addr(slot_index, MOB_X_OFFSET)
                y_addr = mob_slot_addr(slot_index, MOB_Y_OFFSET)
                z_addr = mob_slot_addr(slot_index, MOB_Z_OFFSET)

                builder.if_equal_const(
                    hit,
                    0,
                    lambda slot_index=slot_index, active_addr=active_addr, x_addr=x_addr, y_addr=y_addr, z_addr=z_addr: builder.if_nonzero_cell(
                        active_addr,
                        lambda slot_index=slot_index, x_addr=x_addr, y_addr=y_addr, z_addr=z_addr: builder.if_equal_cells(
                            x_addr,
                            target_x,
                            lambda slot_index=slot_index, y_addr=y_addr, z_addr=z_addr: builder.if_equal_cells(
                                y_addr,
                                target_y,
                                lambda slot_index=slot_index, z_addr=z_addr: builder.if_equal_cells(
                                    z_addr,
                                    PLAYER_Z,
                                    lambda slot_index=slot_index: (
                                        builder.set_cell(hit, 1),
                                        emit_damage_mob_slot(builder, slot_index),
                                    ),
                                ),
                            ),
                        ),
                    ),
                )

        builder.if_nonzero_cell(INPUT_ATTACK, perform_attack)


def emit_process_player(builder: BFBuilder) -> None:
    emit_apply_player_gravity(builder)
    emit_process_player_jump(builder)
    builder.if_equal_const(MOVE_INTENT, MOVE_INTENT_NONE, lambda: builder.clear_cell(PLAYER_MOVE_TIMER))
    builder.if_not_equal_const(
        MOVE_INTENT,
        MOVE_INTENT_NONE,
        lambda: (
            increment_cell(builder, PLAYER_MOVE_TIMER),
            builder.if_nonzero_cell(
                INPUT_SPRINT,
                lambda: (
                    builder.if_equal_const(
                        PLAYER_MOVE_TIMER,
                        PLAYER_SPRINT_INTERVAL,
                        lambda: (
                            builder.clear_cell(PLAYER_MOVE_TIMER),
                            emit_process_player_movement_intent(builder),
                        ),
                    ),
                    builder.if_equal_const(
                        PLAYER_MOVE_TIMER,
                        PLAYER_MOVE_INTERVAL,
                        lambda: (
                            builder.clear_cell(PLAYER_MOVE_TIMER),
                            emit_process_player_movement_intent(builder),
                        ),
                    ),
                ),
            ),
            builder.if_equal_const(
                INPUT_SPRINT,
                0,
                lambda: builder.if_equal_const(
                    PLAYER_MOVE_TIMER,
                    PLAYER_MOVE_INTERVAL,
                    lambda: (
                        builder.clear_cell(PLAYER_MOVE_TIMER),
                        emit_process_player_movement_intent(builder),
                    ),
                ),
            ),
        ),
    )


def emit_try_move_mob_absolute(builder: BFBuilder, slot_index: int, direction: int) -> None:
    dir_addr = mob_slot_addr(slot_index, MOB_DIR_OFFSET)
    x_addr = mob_slot_addr(slot_index, MOB_X_OFFSET)
    y_addr = mob_slot_addr(slot_index, MOB_Y_OFFSET)
    next_dir = {
        MOB_DIR_EAST: MOB_DIR_SOUTH,
        MOB_DIR_SOUTH: MOB_DIR_WEST,
        MOB_DIR_WEST: MOB_DIR_NORTH,
        MOB_DIR_NORTH: MOB_DIR_EAST,
    }[direction]

    if direction == MOB_DIR_EAST:
        builder.if_equal_const(x_addr, WIDTH - 2, lambda: builder.set_cell(dir_addr, next_dir))
        builder.if_not_equal_const(x_addr, WIDTH - 2, lambda: increment_cell(builder, x_addr))
    elif direction == MOB_DIR_SOUTH:
        builder.if_equal_const(y_addr, HEIGHT - 2, lambda: builder.set_cell(dir_addr, next_dir))
        builder.if_not_equal_const(y_addr, HEIGHT - 2, lambda: increment_cell(builder, y_addr))
    elif direction == MOB_DIR_WEST:
        builder.if_equal_const(x_addr, 1, lambda: builder.set_cell(dir_addr, next_dir))
        builder.if_not_equal_const(x_addr, 1, lambda: decrement_cell(builder, x_addr))
    else:
        builder.if_equal_const(y_addr, 1, lambda: builder.set_cell(dir_addr, next_dir))
        builder.if_not_equal_const(y_addr, 1, lambda: decrement_cell(builder, y_addr))


def emit_move_mob_slot(builder: BFBuilder, slot_index: int) -> None:
    dir_addr = mob_slot_addr(slot_index, MOB_DIR_OFFSET)
    builder.if_equal_const(
        dir_addr,
        MOB_DIR_EAST,
        lambda: emit_try_move_mob_absolute(builder, slot_index, MOB_DIR_EAST),
    )
    builder.if_equal_const(
        dir_addr,
        MOB_DIR_SOUTH,
        lambda: emit_try_move_mob_absolute(builder, slot_index, MOB_DIR_SOUTH),
    )
    builder.if_equal_const(
        dir_addr,
        MOB_DIR_WEST,
        lambda: emit_try_move_mob_absolute(builder, slot_index, MOB_DIR_WEST),
    )
    builder.if_equal_const(
        dir_addr,
        MOB_DIR_NORTH,
        lambda: emit_try_move_mob_absolute(builder, slot_index, MOB_DIR_NORTH),
    )


def emit_process_mob_slot(builder: BFBuilder, slot_index: int) -> None:
    active_addr = mob_slot_addr(slot_index, MOB_ACTIVE_OFFSET)
    timer_addr = mob_slot_addr(slot_index, MOB_TIMER_OFFSET)
    gait_addr = mob_slot_addr(slot_index, MOB_GAIT_OFFSET)
    x_addr = mob_slot_addr(slot_index, MOB_X_OFFSET)
    y_addr = mob_slot_addr(slot_index, MOB_Y_OFFSET)
    z_addr = mob_slot_addr(slot_index, MOB_Z_OFFSET)

    builder.if_nonzero_cell(
        active_addr,
        lambda slot_index=slot_index, x_addr=x_addr, y_addr=y_addr, z_addr=z_addr: (
            emit_apply_local_gravity(builder, x_addr, y_addr, z_addr),
            increment_cell(builder, timer_addr),
            builder.if_equal_const(
                timer_addr,
                MOB_MOVE_INTERVAL,
                lambda slot_index=slot_index: (
                    builder.clear_cell(timer_addr),
                    increment_cell(builder, gait_addr),
                    builder.if_equal_const(gait_addr, MOB_GAIT_STEPS, lambda: builder.clear_cell(gait_addr)),
                    emit_move_mob_slot(builder, slot_index),
                ),
            ),
        ),
    )


def emit_process_mobs(builder: BFBuilder) -> None:
    for slot_index in range(MOB_SLOT_COUNT):
        emit_process_mob_slot(builder, slot_index)


def emit_collect_drop(builder: BFBuilder, slot_index: int) -> None:
    block_addr = drop_slot_addr(slot_index, DROP_BLOCK_OFFSET)
    for block_id in PLACEABLE_BLOCKS:
        builder.if_equal_const(
            block_addr,
            block_id,
            lambda block_id=block_id: credit_inventory(builder, block_id),
        )
    clear_drop_slot(builder, slot_index)


def emit_process_drop_slot(builder: BFBuilder, slot_index: int) -> None:
    active_addr = drop_slot_addr(slot_index, DROP_ACTIVE_OFFSET)
    block_x = drop_slot_addr(slot_index, DROP_X_OFFSET)
    block_y = drop_slot_addr(slot_index, DROP_Y_OFFSET)
    block_z = drop_slot_addr(slot_index, DROP_Z_OFFSET)
    age_addr = drop_slot_addr(slot_index, DROP_AGE_OFFSET)

    def try_pickup() -> None:
        builder.if_equal_cells(
            PLAYER_X,
            block_x,
            lambda: builder.if_equal_cells(
                PLAYER_Y,
                block_y,
                lambda: builder.if_equal_cells(
                    PLAYER_Z,
                    block_z,
                    lambda: emit_collect_drop(builder, slot_index),
                ),
            ),
        )

    builder.if_nonzero_cell(active_addr, try_pickup)
    builder.if_nonzero_cell(
        active_addr,
        lambda: (
            builder.if_equal_const(age_addr, MAX_DROP_AGE, lambda: clear_drop_slot(builder, slot_index)),
            builder.if_nonzero_cell(
                active_addr,
                lambda: builder.if_not_equal_const(age_addr, MAX_DROP_AGE, lambda: increment_cell(builder, age_addr)),
            ),
        ),
    )


def emit_process_drops(builder: BFBuilder) -> None:
    for slot_index in range(DROP_SLOT_COUNT):
        emit_process_drop_slot(builder, slot_index)


def emit_tick(builder: BFBuilder) -> None:
    builder.clear_cell(DIRTY)
    builder.clear_cell(LAST_RESULT)

    builder.if_equal_const(ACTION, ACTION_LOAD_CHUNK, lambda: emit_load_chunk(builder))
    builder.if_equal_const(ACTION, ACTION_BREAK, lambda: emit_break_target(builder))
    builder.if_equal_const(ACTION, ACTION_PLACE, lambda: emit_place_target(builder))
    builder.if_equal_const(ACTION, ACTION_SELECT, lambda: emit_select_request(builder))
    builder.if_equal_const(ACTION, ACTION_QUIT, lambda: emit_quit(builder))
    builder.if_equal_const(ACTION, ACTION_NONE, lambda: None)
    emit_update_day_cycle(builder)
    emit_process_pending_drop(builder)
    emit_process_player(builder)
    emit_process_player_attack(builder)
    emit_process_drops(builder)
    emit_process_mobs(builder)
    emit_render_if_requested(builder)

    builder.clear_cell(ACTION)
    builder.clear_cell(REQUEST_BLOCK)
    builder.clear_cell(INPUT_ATTACK)
    builder.set_cell(TICK_DONE, 1)


def main() -> None:
    builder = BFBuilder()
    try:
        init_scalars(builder)
        init_world(builder)

        builder.move_to(RUNNING)
        builder.emit("[")
        builder.clear_cell(TICK_DONE)
        emit_tick(builder)
        builder.move_to(RUNNING)
        builder.emit("]")

        builder.finish(OUTPUT_PATH)
        print(f"wrote {OUTPUT_PATH} ({builder.program_bytes:,} instructions)")
    except Exception:
        builder.cleanup()
        raise


if __name__ == "__main__":
    main()
