use bytes::Bytes;
use crab_nbt::NbtTag;
use gungraun::{prelude::*, Dhat};
use std::{hint::black_box, str::FromStr};

#[cfg(feature = "serde")]
#[path = "../tests/serde/test_data_definitions.rs"]
mod test_data_definitions;
#[path = "../tests/utils.rs"]
mod utils;

fn read_file(path: &str) -> String {
    std::fs::read_to_string(path).expect("file to exist and be valid UTF-8")
}

fn read_file_to_nbt(path: &str) -> NbtTag {
    let data = read_file(path);
    crab_nbt::NbtTag::from_str(&data).expect("snbt to be well formed")
}

#[library_benchmark]
#[bench::large(args = ("tests/data/bigdata.snbt"), setup = read_file)]
fn read(value: String) -> Option<NbtTag> {
    NbtTag::from_str(black_box(&value)).ok()
}

#[library_benchmark]
#[bench::large(args = ("tests/data/bigdata.snbt"), setup = read_file_to_nbt)]
fn write(value: NbtTag) -> String {
    black_box(value).to_string()
}

library_benchmark_group!(name = read_group, benchmarks = read);
library_benchmark_group!(name = write_group, benchmarks = write);

main!(
    config = LibraryBenchmarkConfig::default().tool(Dhat::default()),
    library_benchmark_groups = [read_group, write_group]
);
