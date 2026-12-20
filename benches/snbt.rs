use crab_nbt::NbtTag;
use criterion::{criterion_group, criterion_main, BatchSize, Criterion, Throughput};
use std::hint::black_box;
use std::str::FromStr;

#[path = "../tests/utils.rs"]
mod utils;

fn bench_read(criterion: &mut Criterion, file_name: &str, s: &str) {
    let mut group = criterion.benchmark_group("read");
    group.throughput(Throughput::Bytes(s.len() as u64));

    group.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || s,
            |s| NbtTag::from_str(s).expect("Failed to parse NBT"),
            BatchSize::SmallInput,
        )
    });
}

fn bench_write(criterion: &mut Criterion, file_name: &str, nbt: NbtTag) {
    let mut group = criterion.benchmark_group("write");

    group.bench_function(file_name, |b| {
        b.iter_batched_ref(
            || nbt.clone(),
            |nbt| black_box(nbt).to_string(),
            BatchSize::SmallInput,
        )
    });
}

fn benchmark(criterion: &mut Criterion) {
    let bigdata = std::fs::read_to_string("tests/data/bigdata.snbt")
        .expect("file to exist and be valid UTF-8");
    bench_read(criterion, "bigdata", &bigdata);
    let bigdata = NbtTag::from_str(&bigdata).expect("valid snbt");
    bench_write(criterion, "bigdata", bigdata.clone());
}

criterion_group!(benches, benchmark);
criterion_main!(benches);
