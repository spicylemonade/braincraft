# Memory Layout

The rendered build treats the Brainfuck tape as a headless simulation/state buffer shared with the Rust host.

## Active Chunk Shape

- width: `16`
- height: `16`
- depth: `16`
- cells: `4096`

World storage is flattened in `z-major` order:

`index = z * 256 + y * 16 + x`

The Rust host, the Brainfuck generator, and the shared protocol helpers all use that same addressing contract.

## Logical Block IDs

- `0`: air
- `1`: grass
- `2`: dirt
- `3`: stone
- `4`: sand
- `5`: gravel
- `6`: log
- `7`: leaves

## Scalar State

- `0`: running flag
- `1`: host action code
- `2`: action/local target `x`
- `3`: action/local target `y`
- `4`: action/local target `z`
- `5`: selected block id
- `6..13`: inventory array indexed by block id
- `14`: world dirty flag
- `15`: tick-done flag
- `16`: requested selected block id
- `17`: last action result
- `18`: player local `x`
- `19`: player local `y`
- `20`: player local `z`
- `21`: current chunk `x` low byte
- `22`: current chunk `y` low byte
- `23`: requested chunk `x` low byte
- `24`: requested chunk `y` low byte
- `25`: render mode
- `26`: render request
- `27..30`: day/night state
- `31..44`: input and player movement/jump state
- `45..49`: pending drop event
- `50`: current chunk `x` high byte
- `51`: current chunk `y` high byte
- `52`: requested chunk `x` high byte
- `53`: requested chunk `y` high byte

## Drop Region

- `54..101`: `8` fixed drop slots

Each slot uses `6` cells:

- `active`
- `block_id`
- `x`
- `y`
- `z`
- `age`

## Material And Mob Tables

- `102..125`: block-face material table
- `126..143`: live mob slots
- `144..319`: mob render definition table

## Scratch Region

- `320..447`: temporary cells reserved by the generator for comparisons, copies, and nested control flow

The generator treats scratch cells like a stack and does not reuse a cell while a nested branch is still active.

## World And Derived Regions

- `448..4543`: active chunk voxel array
- `4544..4551`: nearby interaction scratch cells
- `4552..4807`: surface-height map (`16x16`)
- `4808..5063`: surface-block map (`16x16`)
- `5064..5831`: Brainfuck surface framebuffer (`16x16x3`)

## Initial State

- running starts at `1`
- selected block starts as grass
- inventory starts with a small block-specific stock
- current/request chunk ids are initialized to the spawn chunk
- player local position starts at the chunk center
- drop slots and mob slots start cleared
- tick-done is raised once init finishes and after every processed host tick

## Terrain Loading

The checked-in `game.bf` no longer depends on a baked `8x8` runtime chunk library. On chunk-load actions, the BF core now:

1. reads the requested chunk identity bytes
2. hashes them inside the VM
3. selects one of a small set of BF-owned chunk terrain archetypes
4. writes that archetype into the active chunk world region
5. refreshes surface maps and reseeds chunk-local mob slots

## Main Loop

1. Clear per-tick flags.
2. Process host-written action and input cells.
3. Apply chunk loading, place/break, selection, attack, and quit logic.
4. Advance day/night, drops, player state, and mob state.
5. Clear transient request cells.
6. Raise `TICK_DONE` so the host VM can pause and mirror state.
