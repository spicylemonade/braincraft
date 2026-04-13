# Engine Protocol

The rendered build splits responsibilities between a Rust host and a generated Brainfuck simulation core.

## Ownership

Brainfuck owns:

- chunk terrain selection/loading from chunk identity
- active chunk voxel storage
- surface maps
- selected block state
- inventory counts
- drop-slot state
- place/break mutation rules
- day/night state
- most player and mob tick-state updates
- quit state

The Rust host owns:

- window creation
- software rendering
- mouse-look and smooth camera motion
- raycast targeting
- logical chunk cache/mirroring around the active BF chunk
- writing action/input/chunk request cells into the tape
- a small anti-bad-step post-move safety correction

## Per-Tick Handshake

1. The host writes action/input/chunk-request cells into the tape.
2. The host clears `TICK_DONE`.
3. The embedded VM runs until Brainfuck sets `TICK_DONE` back to `1`.
4. The host mirrors dirty/result/select/inventory/drop/mob/surface/world state back out of the tape.
5. If the active chunk changed, the host updates its logical chunk cache and renderer-facing mirrors.

## Action And Chunk Cells

- `ACTION = 1`
- `ACTION_X = 2`
- `ACTION_Y = 3`
- `ACTION_Z = 4`
- `REQUEST_BLOCK = 16`
- `PLAYER_X = 18`
- `PLAYER_Y = 19`
- `PLAYER_Z = 20`
- `CURRENT_CHUNK_X = 21` low byte
- `CURRENT_CHUNK_Y = 22` low byte
- `REQUEST_CHUNK_X = 23` low byte
- `REQUEST_CHUNK_Y = 24` low byte
- `CURRENT_CHUNK_X_HI = 50`
- `CURRENT_CHUNK_Y_HI = 51`
- `REQUEST_CHUNK_X_HI = 52`
- `REQUEST_CHUNK_Y_HI = 53`

Action codes:

- `0`: idle
- `1`: break block at `ACTION_X/Y/Z`
- `2`: place selected block at `ACTION_X/Y/Z`
- `3`: set selected block to `REQUEST_BLOCK`
- `4`: quit
- `5`: load/generate chunk for the requested chunk id bytes
- `6`: attack

## Status Cells

- `RUNNING = 0`: `1` while the game should keep running
- `SELECTED = 5`: current selected block id
- `INVENTORY_START = 6`: inventory array indexed by block id
- `DIRTY = 14`: set to `1` when a place/break/load changed active chunk state
- `TICK_DONE = 15`: synchronization point for the host VM
- `LAST_RESULT = 17`: result code from the last processed action
- `DROP_START = 54`: fixed drop-slot table used for visible item drops

Result codes:

- `0`: no-op or ignored request
- `1`: successful break
- `2`: successful place
- `3`: selection changed
- `4`: quit processed
- `5`: chunk load/generated
- `6`: attack hit
- `7`: attack kill

## Terrain Semantics

The host no longer requests one of a baked runtime `8x8` template chunks. Instead it sends logical chunk identity bytes, and the BF core hashes those bytes to choose one of its terrain archetypes at load time.

Rust still keeps a logical chunk cache keyed by full chunk coordinates, but the authoritative active chunk contents are whatever the BF VM writes into `WORLD_START`.

## Target Semantics

The host computes voxel targeting by raycasting through the mirrored world:

- break actions send the coordinates of the block hit by the ray
- place actions send the coordinates of the empty neighbor cell adjacent to the hit face
- idle ticks still matter because they let Brainfuck advance drops, day/night, mobs, and player state

If the host sends out-of-bounds vertical coordinates, the BF core safely ignores the request.
