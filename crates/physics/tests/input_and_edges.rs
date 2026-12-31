//! Input cancellation, determinism, and extreme velocity edge cases.

use rapidbot_physics::math::Vec3;
use rapidbot_physics::{Keys, Player};
use rapidbot_world::chunk::Chunk;
use rapidbot_world::tags::Tags;
use rapidbot_world::{DimensionHeight, Registry, World};

fn state(name: &str) -> u32 {
    let r = Registry::get();
    let block = r.block_by_name(name).unwrap();
    r.states.iter().position(|s| s.block == block.id).unwrap() as u32
}

fn flat_world() -> World {
    let mut world = World::new(DimensionHeight::OVERWORLD);
    let floor = state("minecraft:stone");
    for cx in -2..=2 {
        for cz in -2..=2 {
            world.insert_chunk(cx, cz, Chunk::empty(24));
            for x in 0..16 {
                for z in 0..16 {
                    world.set_block_state(cx * 16 + x, 63, cz * 16 + z, floor);
                }
            }
        }
    }
    world
}

fn player_at(x: f64, y: f64, z: f64) -> Player {
    let mut p = Player::new();
    p.y_rot = 0.0;
    p.set_pos(Vec3::new(x, y, z));
    p
}

fn settle(p: &mut Player, world: &World, tags: &Tags) {
    p.tick(world, tags);
    p.tick(world, tags);
    assert!(p.on_ground);
}

/// Snapshot used for determinism checks.
fn snapshot(p: &Player) -> (Vec3, Vec3, f32, f32, bool, bool) {
    (
        p.pos,
        p.delta_movement,
        p.y_rot,
        p.x_rot,
        p.on_ground,
        p.sprinting,
    )
}

#[test]
fn opposing_forward_and_back_cancel() {
    let world = flat_world();
    let tags = Tags::default();
    let mut p = player_at(0.5, 64.0, 0.5);
    settle(&mut p, &world, &tags);
    let start = p.pos;
    p.held_keys = Keys {
        forward: true,
        backward: true,
        ..Keys::default()
    };
    for _ in 0..40 {
        p.tick(&world, &tags);
    }
    assert_eq!(p.xxa, 0.0);
    assert_eq!(p.zza, 0.0);
    assert_eq!(p.pos.x, start.x);
    assert_eq!(p.pos.z, start.z);
    assert!((p.delta_movement.x).abs() < 1e-12);
    assert!((p.delta_movement.z).abs() < 1e-12);
}

#[test]
fn opposing_strafe_keys_cancel() {
    let world = flat_world();
    let tags = Tags::default();
    let mut p = player_at(0.5, 64.0, 0.5);
    settle(&mut p, &world, &tags);
    let start = p.pos;
    p.held_keys = Keys {
        left: true,
        right: true,
        ..Keys::default()
    };
    for _ in 0..40 {
        p.tick(&world, &tags);
    }
    assert_eq!(p.xxa, 0.0);
    assert_eq!(p.zza, 0.0);
    assert_eq!(p.pos, start);
}

#[test]
fn forward_plus_back_with_strafe_only_strafes() {
    let world = flat_world();
    let tags = Tags::default();
    let mut p = player_at(0.5, 64.0, 0.5);
    settle(&mut p, &world, &tags);
    let start = p.pos;
    p.held_keys = Keys {
        forward: true,
        backward: true,
        left: true,
        ..Keys::default()
    };
    for _ in 0..40 {
        p.tick(&world, &tags);
    }
    // Forward/back cancel; left still produces lateral motion. Yaw 0 faces
    // +z, so a positive xxa (left) walks toward +x.
    assert_eq!(p.zza, 0.0);
    assert!(p.xxa > 0.0);
    assert!(p.pos.x > start.x, "x {} vs start {}", p.pos.x, start.x);
    assert!((p.pos.z - start.z).abs() < 1e-9);
}

#[test]
fn identical_input_sequences_are_deterministic() {
    let world = flat_world();
    let tags = Tags::default();
    let run = || {
        let mut p = player_at(0.5, 64.0, 0.5);
        settle(&mut p, &world, &tags);
        let script = [
            Keys {
                forward: true,
                ..Keys::default()
            },
            Keys {
                forward: true,
                sprint: true,
                ..Keys::default()
            },
            Keys {
                forward: true,
                jump: true,
                ..Keys::default()
            },
            Keys {
                left: true,
                ..Keys::default()
            },
            Keys::default(),
        ];
        for keys in script {
            p.held_keys = keys;
            for _ in 0..8 {
                p.tick(&world, &tags);
            }
        }
        snapshot(&p)
    };
    assert_eq!(run(), run());
}

#[test]
fn tiny_residual_velocity_decays_to_rest_on_ground() {
    let world = flat_world();
    let tags = Tags::default();
    let mut p = player_at(0.5, 64.0, 0.5);
    settle(&mut p, &world, &tags);
    p.delta_movement = Vec3::new(1e-12, 0.0, -1e-12);
    for _ in 0..5 {
        p.tick(&world, &tags);
    }
    assert!(p.on_ground);
    assert!((p.delta_movement.x).abs() < 1e-15);
    assert!((p.delta_movement.z).abs() < 1e-15);
    assert_eq!(p.pos.y, 64.0);
}

#[test]
fn huge_downward_velocity_still_lands_on_the_floor() {
    let world = flat_world();
    let tags = Tags::default();
    let mut p = player_at(0.5, 200.0, 0.5);
    p.delta_movement = Vec3::new(0.0, -100.0, 0.0);
    for _ in 0..40 {
        p.tick(&world, &tags);
        if p.on_ground {
            break;
        }
    }
    assert!(p.on_ground);
    assert_eq!(p.pos.y, 64.0);
    // After impact the vertical motion is the usual grounded gravity residue.
    assert_eq!(p.delta_movement.y, -0.0784000015258789);
}

#[test]
fn huge_horizontal_velocity_clips_against_a_wall() {
    let mut world = flat_world();
    let tags = Tags::default();
    let stone = state("minecraft:stone");
    for y in 64..68 {
        world.set_block_state(4, y, 0, stone);
    }
    let mut p = player_at(0.5, 64.0, 0.5);
    settle(&mut p, &world, &tags);
    p.delta_movement = Vec3::new(50.0, 0.0, 0.0);
    p.tick(&world, &tags);
    assert!(p.horizontal_collision);
    // Half-width is 0.3f32 as f64.
    assert_eq!(p.pos.x, 4.0 - (0.3f32 as f64));
}

#[test]
fn standing_exactly_on_chunk_seam_stays_supported() {
    let world = flat_world();
    let tags = Tags::default();
    // Chunk seam at x = 0 / z = 0 between chunks (-1,-1), (-1,0), (0,-1), (0,0).
    let mut p = player_at(0.0, 64.0, 0.0);
    settle(&mut p, &world, &tags);
    for _ in 0..20 {
        p.tick(&world, &tags);
    }
    assert!(p.on_ground);
    assert_eq!(p.pos.y, 64.0);
}
