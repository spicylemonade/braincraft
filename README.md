# Braincraft

`Braincraft` is a rendered voxel prototype with a Brainfuck-owned gameplay core and a Rust host for windowing, rendering, input, and chunk mirroring.

## Ownership Split

Rust owns:

- window creation and frame presentation
- mouse-look and smoothed camera follow
- 3D software rendering and raycast targeting
- logical chunk cache/mirroring for nearby chunks
- a small post-move safety correction that prevents large snap-up steps

The generated `game.bf` owns:

- active chunk terrain loading from chunk identity
- deterministic chunk terrain selection inside the VM
- voxel world storage
- surface maps
- selected block state and inventory
- block breaking, visible drops, and BF-side placement mutation
- day/night state
- mob slot state and most simulation tick logic

## Files

- `Cargo.toml`: Rust crate metadata and runtime dependencies
- `src/protocol.rs`: Rust copy of the tape/action contract
- `src/bf_vm.rs`: embedded Brainfuck VM
- `src/game_core.rs`: Rust mirror/cache around the Brainfuck state
- `src/render.rs`: software voxel renderer and raycaster helpers
- `src/app.rs`: `winit` + `pixels` runtime loop
- `src/main.rs`: entrypoint
- `braincraft_protocol.py`: shared constants for generator and host
- `tools/build_game.py`: Brainfuck code generator
- `game.bf.gz`: compressed generated Brainfuck gameplay core (decompress with `gunzip -k game.bf.gz`)
- `notes/memory-layout.md`: tape map
- `notes/engine-protocol.md`: host/BF bridge contract

## Requirements

- Rust toolchain with Cargo
- Python 3 only if you want to regenerate `game.bf`

Python is build tooling only. Running the game does not require Python.

## Build

The repository includes `game.bf.gz` (the compressed Brainfuck core). Decompress it before your first run:

```bash
gunzip -k game.bf.gz
```

To regenerate it from scratch instead:

```bash
python3 tools/build_game.py
```

If you want a generator guard:

```bash
env BRAINCRAFT_MAX_PROGRAM_BYTES=1500000000 python3 tools/build_game.py
```

Build the Rust runtime with:

```bash
cargo build
```

## Run

Launch the game with:

```bash
cargo run
```

For a non-window smoke check:

```bash
cargo run -- --headless-smoke
```

## Controls

- `W A S D`: move
- `Space`: jump
- mouse: look around
- `Left Shift`: sprint
- left click: attack mob or break targeted block
- right click: place the selected block
- mouse wheel or `1..7`: change selected block
- `Tab`: toggle Rust 3D vs Brainfuck surface mode
- `Esc`: quit

Walking into a dropped item lets the Brainfuck core collect it into inventory.

## World Rules

- the active BF chunk is `16x16x16`
- horizontal world coordinates are logically unbounded and mirrored through a Rust chunk cache
- BF terrain load now hashes chunk identity and chooses one of a small set of VM-owned terrain archetypes at runtime
- block ids are `0=air`, `1=grass`, `2=dirt`, `3=stone`, `4=sand`, `5=gravel`, `6=log`, `7=leaves`
- inventory is block-indexed
- breaking blocks spawns visible drops first; inventory is credited on pickup
- placing blocks now mutates the BF world state instead of a Rust-only shortcut

## Brainfuck Runtime Assumptions

The embedded VM models a standard Brainfuck environment:

- cells are `8-bit` and wrap on overflow/underflow
- the tape is zero-initialized
- the pointer may grow right as needed
- the generated core uses no stdin/stdout terminal gameplay I/O

## Scope Limits

This is still a compact prototype, not full Minecraft. The current BF terrain generator uses deterministic chunk archetypes rather than a full noise stack, and the Rust host still keeps rendering, raycasting, chunk mirroring, and the final anti-bad-step safety correction.
