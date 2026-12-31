//! Micro-benchmarks for block collision gathering.
//!
//! Run locally (not in hosted CI):
//! `cargo bench -p rapidbot-world --bench collision`

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use rapidbot_world::aabb::Aabb;
use rapidbot_world::chunk::Chunk;
use rapidbot_world::collision::{any_block_collision, block_collisions};
use rapidbot_world::{DimensionHeight, Registry, World};

fn state(name: &str) -> u32 {
    let r = Registry::get();
    let block = r.block_by_name(name).unwrap();
    r.states.iter().position(|s| s.block == block.id).unwrap() as u32
}

fn flat_world() -> World {
    let mut world = World::new(DimensionHeight::OVERWORLD);
    let floor = state("minecraft:stone");
    for cx in -1..=1 {
        for cz in -1..=1 {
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

fn collision_benches(c: &mut Criterion) {
    let world = flat_world();
    let registry = Registry::get();
    // Player-sized box sitting on the floor: intersects the stone layer.
    let on_floor = Aabb::new(0.2, 64.0, 0.2, 0.8, 65.8, 0.8);
    // Box in open air: no collisions; emptiness checks should short-circuit.
    let in_air = Aabb::new(0.2, 70.0, 0.2, 0.8, 71.8, 0.8);

    let mut group = c.benchmark_group("block_collision");

    group.bench_function("collect_on_floor", |b| {
        b.iter(|| {
            black_box(block_collisions(
                black_box(&world),
                black_box(registry),
                black_box(&on_floor),
            ))
        });
    });

    group.bench_function("any_on_floor", |b| {
        b.iter(|| {
            black_box(any_block_collision(
                black_box(&world),
                black_box(registry),
                black_box(&on_floor),
            ))
        });
    });

    // Pre-fix emptiness check: allocate the full list then test is_empty.
    group.bench_function("collect_is_empty_on_floor", |b| {
        b.iter(|| {
            black_box(
                block_collisions(black_box(&world), black_box(registry), black_box(&on_floor))
                    .is_empty(),
            )
        });
    });

    group.bench_function("collect_in_air", |b| {
        b.iter(|| {
            black_box(block_collisions(
                black_box(&world),
                black_box(registry),
                black_box(&in_air),
            ))
        });
    });

    group.bench_function("any_in_air", |b| {
        b.iter(|| {
            black_box(any_block_collision(
                black_box(&world),
                black_box(registry),
                black_box(&in_air),
            ))
        });
    });

    group.bench_function("collect_is_empty_in_air", |b| {
        b.iter(|| {
            black_box(
                block_collisions(black_box(&world), black_box(registry), black_box(&in_air))
                    .is_empty(),
            )
        });
    });

    group.finish();
}

criterion_group!(benches, collision_benches);
criterion_main!(benches);
