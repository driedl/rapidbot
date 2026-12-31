# Benchmarks

Criterion micro-benchmarks cover the hottest local paths. They are for
**local** measurement only — hosted CI does not run them (lean CI; see
[AGENTS.md](../AGENTS.md)).

## Run

From the repo root, after generating game data ([data.md](data.md)):

```sh
# Protocol framing + packet encode/decode
cargo bench -p rapidbot-protocol --bench frame

# Player physics tick
cargo bench -p rapidbot-physics --bench tick

# Block collision gather / short-circuit
cargo bench -p rapidbot-world --bench collision

# A* pathfinding on a flat floor
cargo bench -p rapidbot-client --bench path
```

Faster smoke timing (still useful for relative comparisons):

```sh
cargo bench -p rapidbot-protocol --bench frame -- \
  --warm-up-time 1 --measurement-time 3 --sample-size 40
```

HTML reports land under `target/criterion/` (gitignored). Compare two
checkouts with criterion’s usual `--save-baseline` / `--baseline` flags.

## What each bench hits

| Bench | Crate | Workload |
|---|---|---|
| `frame` | `rapidbot-protocol` | `FrameEncoder` / `FrameDecoder` (plain, below-threshold, compressed), `MovePlayerPosRot` and `PlayerInput` body encode/decode |
| `tick` | `rapidbot-physics` | `Player::tick` idle, walk, sprint-jump, and walk with entity colliders on a flat stone floor |
| `collision` | `rapidbot-world` | `block_collisions` collect vs `any_block_collision` short-circuit on floor and in air |
| `path` | `rapidbot-client` | `path::find` to nearby columns on open ground |

## Baseline numbers

Recorded on this change’s Cloud Agent host (linux x86_64, rustc 1.101,
criterion 0.5, `--warm-up-time 1 --measurement-time 3 --sample-size 40`).
Times are criterion’s middle estimate; treat them as relative, not absolute
guarantees across machines.

### Protocol (`frame`)

| Benchmark | Before | After |
|---|---|---|
| `frame_encode_below_threshold/16` | 20.8 ns | **8.3 ns** (−60%) |
| `frame_encode_below_threshold/64` | 18.9 ns | **8.0 ns** (−58%) |
| `frame_encode_below_threshold/200` | 22.4 ns | **10.2 ns** (−54%) |
| `frame_encode_plain/16` | 6.95 ns | ~7.5 ns (noise) |
| `frame_encode_compressed/512` | 15.5 µs | ~15.8 µs (noise) |
| `frame_decode/64` | 26.4 ns | ~26.5 ns |
| `move_player_pos_rot_encode` | 109 ns | ~109 ns |
| `move_player_pos_rot_decode` | 18.8 ns | ~16.9 ns |
| `player_input_to_frame_bytes` | 21.2 ns | ~21.0 ns |

The below-threshold win comes from writing `length + VarInt(0) + payload`
straight into the output buffer instead of allocating a temporary body Vec
on every small compressed-mode packet (the common post-`SetCompression`
path).

### Physics (`tick`)

| Benchmark | Time |
|---|---|
| `idle_on_ground` | ~6.3 µs |
| `walk_forward` | ~4.9–5.1 µs |
| `sprint_jump` | ~5.1 µs |
| `walk_with_entity_colliders` | ~5.0–5.1 µs |

`Player::no_collision` now uses `any_block_collision_with` so emptiness
probes do not allocate a full collider list.

### Collision (`collision`)

| Benchmark | Time | Notes |
|---|---|---|
| `collect_on_floor` | ~829 ns | full `Vec` of shapes |
| `any_on_floor` | ~878 ns | short-circuits; no `Vec` |
| `collect_is_empty_on_floor` | ~828 ns | old emptiness pattern |
| `collect_in_air` / `any_in_air` | ~820 / ~861 ns | full scan either way; `any` skips the empty allocation |

### Path (`path`)

| Benchmark | Time |
|---|---|
| `column/5_5` | ~24 µs |
| `column/10_10` | ~44 µs |
| `column/20_0` | ~76 µs |

`line_walkable` uses `any_block_collision` instead of
`block_collisions(...).is_empty()`.
