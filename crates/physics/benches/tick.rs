//! Micro-benchmarks for the player physics tick.
//!
//! Run locally (not in hosted CI):
//! `cargo bench -p rapidbot-physics --bench tick`

use criterion::{Criterion, black_box, criterion_group, criterion_main};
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

fn settle(p: &mut Player, world: &World, tags: &Tags) {
    p.tick(world, tags);
    p.tick(world, tags);
}

fn physics_tick(c: &mut Criterion) {
    let world = flat_world();
    let tags = Tags::default();

    let mut group = c.benchmark_group("player_tick");

    group.bench_function("idle_on_ground", |b| {
        let mut p = Player::new();
        p.y_rot = 0.0;
        p.set_pos(Vec3::new(0.5, 64.0, 0.5));
        settle(&mut p, &world, &tags);
        b.iter(|| {
            p.tick(black_box(&world), black_box(&tags));
            black_box(p.pos);
        });
    });

    group.bench_function("walk_forward", |b| {
        let mut p = Player::new();
        p.y_rot = 0.0;
        p.set_pos(Vec3::new(0.5, 64.0, 0.5));
        settle(&mut p, &world, &tags);
        p.held_keys = Keys {
            forward: true,
            ..Keys::default()
        };
        b.iter(|| {
            p.tick(black_box(&world), black_box(&tags));
            black_box(p.pos);
        });
    });

    group.bench_function("sprint_jump", |b| {
        let mut p = Player::new();
        p.y_rot = 0.0;
        p.set_pos(Vec3::new(0.5, 64.0, 0.5));
        settle(&mut p, &world, &tags);
        p.held_keys = Keys {
            forward: true,
            sprint: true,
            jump: true,
            ..Keys::default()
        };
        b.iter(|| {
            p.tick(black_box(&world), black_box(&tags));
            black_box(p.pos);
        });
    });

    group.bench_function("walk_with_entity_colliders", |b| {
        let mut p = Player::new();
        p.y_rot = 0.0;
        p.set_pos(Vec3::new(0.5, 64.0, 0.5));
        settle(&mut p, &world, &tags);
        // Non-empty collider lists exercise the entity-collision branch of
        // the tick (nearby AABB probes during travel).
        p.entity_colliders = (0..8)
            .map(|i| {
                rapidbot_world::Aabb::new(2.0 + i as f64, 64.0, 2.0, 2.6 + i as f64, 65.8, 2.6)
            })
            .collect();
        p.living_entity_boxes = p.entity_colliders.clone();
        p.held_keys = Keys {
            forward: true,
            ..Keys::default()
        };
        b.iter(|| {
            p.tick(black_box(&world), black_box(&tags));
            black_box(p.pos);
        });
    });

    group.finish();
}

criterion_group!(benches, physics_tick);
criterion_main!(benches);
