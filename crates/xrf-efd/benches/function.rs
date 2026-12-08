//! What an evaluation function costs to read and write, once per tool run or archive entry that opens it, and to
//! evaluate and bucket, once per question the game's AI asks of it.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::ChunkWriter;
use xrf_efd::{EfdDataFormat, EfdFile, EfdPattern, EfdVariable};

/// A float function of one pattern over every input, as every shipped function is: `ranges` sizes its inputs.
///
/// The shipped 24 run from one input of 15 (`terraintype.efd`, 104 bytes) to four of 20, 3, 3 and 3
/// (`fincreatureeffectiveness.efd`, 540 weights, 2240 bytes).
fn function(ranges: &[u32]) -> EfdFile {
  let variables: Vec<EfdVariable> = ranges
    .iter()
    .zip(0u32..)
    .map(|(range, kind)| EfdVariable { range: *range, kind })
    .collect();
  let weights: u32 = ranges.iter().product();

  EfdFile {
    builder_version: EfdFile::CURRENT_VERSION,
    data_format: EfdDataFormat::Float,
    function_type: 65,
    minimum_result: 5.0,
    maximum_result: 100.0,
    patterns: vec![EfdPattern {
      variables: (0..u32::try_from(variables.len()).expect("inputs fit")).collect(),
    }],
    variables,
    parameters: (0..weights).map(|index| f64::from(index % 97) + 0.5).collect(),
  }
}

fn bench_function(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("function");

  for (name, ranges) in [("1_input", &[15][..]), ("4_inputs", &[20, 3, 3, 3][..])] {
    let function: EfdFile = function(ranges);
    let mut writer: ChunkWriter = ChunkWriter::new();

    function.write(&mut writer).expect("writes");

    let bytes: Vec<u8> = writer.buffer;
    // The last bucket of every input, which selects the last weight.
    let values: Vec<u32> = ranges.iter().map(|range| range - 1).collect();

    assert_eq!(EfdFile::read_from_bytes(bytes.clone()).expect("reads"), function);
    assert!(function.evaluate(&values).is_ok());

    group.throughput(Throughput::Bytes(bytes.len() as u64));
    group.bench_function(format!("read_from_bytes/{name}"), |bencher| {
      bencher.iter_batched(
        || bytes.clone(),
        |bytes| black_box(EfdFile::read_from_bytes(bytes).expect("reads")),
        BatchSize::SmallInput,
      );
    });
    group.bench_function(format!("write/{name}"), |bencher| {
      bencher.iter(|| {
        let mut writer: ChunkWriter = ChunkWriter::new();

        black_box(&function).write(&mut writer).expect("writes");
        black_box(writer.buffer)
      });
    });

    group.throughput(Throughput::Elements(1));
    group.bench_function(format!("evaluate/{name}"), |bencher| {
      bencher.iter(|| black_box(black_box(&function).evaluate(black_box(&values)).expect("evaluates")));
    });
    group.bench_function(format!("get_discrete_value/{name}"), |bencher| {
      bencher.iter(|| black_box(black_box(&function).get_discrete_value(black_box(61.3), black_box(20))));
    });
  }

  group.finish();
}

criterion_group!(benches, bench_function);
criterion_main!(benches);
