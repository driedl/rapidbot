//! Micro-benchmarks for protocol framing and hot packet encode/decode.
//!
//! Run locally (not in hosted CI):
//! `cargo bench -p rapidbot-protocol --bench frame`

use criterion::{BenchmarkId, Criterion, Throughput, black_box, criterion_group, criterion_main};
use rapidbot_buf::{Decode, to_bytes};
use rapidbot_protocol::Packet;
use rapidbot_protocol::frame::{FrameDecoder, FrameEncoder};
use rapidbot_protocol::packets::play::{Input, Vec3, serverbound};

fn sample_move_packet() -> serverbound::MovePlayerPosRot {
    serverbound::MovePlayerPosRot {
        pos: Vec3 {
            x: -12.5,
            y: 64.125,
            z: 1000.0,
        },
        y_rot: 180.0,
        x_rot: 45.0,
        flags: 1,
    }
}

fn sample_input_packet() -> serverbound::PlayerInput {
    serverbound::PlayerInput {
        input: Input {
            forward: true,
            sprint: true,
            ..Input::default()
        },
    }
}

fn encode_plain(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_encode_plain");
    for &n in &[16usize, 256, 1024] {
        let packet: Vec<u8> = (0..n).map(|i| (i * 7) as u8).collect();
        group.throughput(Throughput::Bytes(n as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &packet, |b, packet| {
            let mut enc = FrameEncoder::default();
            let mut out = Vec::with_capacity(n + 8);
            b.iter(|| {
                out.clear();
                enc.encode(black_box(packet), &mut out).unwrap();
                black_box(&out);
            });
        });
    }
    group.finish();
}

fn encode_below_threshold(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_encode_below_threshold");
    // After SetCompression the common path is small packets under the
    // threshold: length + VarInt(0) + payload, no zlib.
    for &n in &[16usize, 64, 200] {
        let packet: Vec<u8> = (0..n).map(|i| (i * 3) as u8).collect();
        group.throughput(Throughput::Bytes(n as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &packet, |b, packet| {
            let mut enc = FrameEncoder::default();
            enc.set_compression(256);
            let mut out = Vec::with_capacity(n + 16);
            b.iter(|| {
                out.clear();
                enc.encode(black_box(packet), &mut out).unwrap();
                black_box(&out);
            });
        });
    }
    group.finish();
}

fn encode_compressed(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_encode_compressed");
    for &n in &[512usize, 4096] {
        let packet: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
        group.throughput(Throughput::Bytes(n as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &packet, |b, packet| {
            let mut enc = FrameEncoder::default();
            enc.set_compression(256);
            let mut out = Vec::with_capacity(n);
            b.iter(|| {
                out.clear();
                enc.encode(black_box(packet), &mut out).unwrap();
                black_box(&out);
            });
        });
    }
    group.finish();
}

fn decode_roundtrip(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_decode");
    for &n in &[64usize, 1024] {
        let packet: Vec<u8> = (0..n).map(|i| (i * 5) as u8).collect();
        let mut enc = FrameEncoder::default();
        enc.set_compression(256);
        let mut wire = Vec::new();
        enc.encode(&packet, &mut wire).unwrap();
        group.throughput(Throughput::Bytes(wire.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &wire, |b, wire| {
            let mut dec = FrameDecoder::default();
            dec.set_compression(256);
            b.iter(|| {
                dec.feed(black_box(wire));
                let got = dec.next_packet().unwrap().unwrap();
                assert_eq!(got.len(), n);
                black_box(got);
            });
        });
    }
    group.finish();
}

fn packet_encode_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("packet_body");
    let move_packet = sample_move_packet();
    let input_packet = sample_input_packet();

    group.bench_function("move_player_pos_rot_encode", |b| {
        b.iter(|| black_box(to_bytes(black_box(&move_packet))));
    });
    group.bench_function("move_player_pos_rot_decode", |b| {
        let bytes = to_bytes(&move_packet);
        b.iter(|| {
            black_box(
                serverbound::MovePlayerPosRot::decode(&mut black_box(bytes.as_slice())).unwrap(),
            )
        });
    });
    group.bench_function("player_input_to_frame_bytes", |b| {
        b.iter(|| black_box(input_packet.to_frame_bytes()));
    });
    group.finish();
}

criterion_group!(
    benches,
    encode_plain,
    encode_below_threshold,
    encode_compressed,
    decode_roundtrip,
    packet_encode_decode
);
criterion_main!(benches);
