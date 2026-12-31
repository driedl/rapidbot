//! Micro-benchmarks for A* pathfinding over a flat stone floor.
//!
//! Run locally (not in hosted CI):
//! `cargo bench -p rapidbot-client --bench path`

use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use rapidbot_client::path::{Goal, find};
use rapidbot_physics::math::Vec3;
use rapidbot_world::chunk::Chunk;
use rapidbot_world::{DimensionHeight, World};

fn flat() -> World {
    let mut world = World::new(DimensionHeight::OVERWORLD);
    for cx in -2..=2 {
        for cz in -2..=2 {
            world.insert_chunk(cx, cz, Chunk::empty(24));
            for x in 0..16 {
                for z in 0..16 {
                    world.set_block_state(cx * 16 + x, 63, cz * 16 + z, 1);
                }
            }
        }
    }
    world
}

fn pathfinding(c: &mut Criterion) {
    let world = flat();
    let start = Vec3::new(0.5, 64.0, 0.5);
    let mut group = c.benchmark_group("path_find");

    for &(dx, dz) in &[(5, 5), (10, 10), (20, 0)] {
        group.bench_with_input(
            BenchmarkId::new("column", format!("{dx}_{dz}")),
            &(dx, dz),
            |b, &(dx, dz)| {
                b.iter(|| {
                    let path = find(
                        black_box(&world),
                        black_box(start),
                        black_box(Goal::Column { x: dx, z: dz }),
                        black_box(40_000),
                    )
                    .unwrap();
                    black_box(path.points.len());
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, pathfinding);
criterion_main!(benches);
