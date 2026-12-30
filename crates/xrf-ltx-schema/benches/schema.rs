//! Cost of reading schema files and of writing them, over 120 schemas in 40 files, about what a game exports.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading, LtxSchemaWriter};

const FILES: usize = 40;
const SCHEMAS: usize = 3;

/// Renders the schemas of one kind: its own, a part and a shared value.
fn render_file(file: usize) -> String {
  format!(
    "[$kind_{file}]
@kind = kind_{file}
@description = \"Definition of the kind {file}.\"
name = string
name.description = \"Name that the game shows.\"
weight = {{ type = f32, minimum = 0, unit = kilograms, default = 0.5 }}
weight.description = \"Weight of one, which the pack adds up.\"
position = ?vector
modes = {{ items = {{ enum = [single, burst, automatic] }}, min_items = 1, default = [single] }}
modes.description = \"Fire modes, in the order that the key steps through.\"
action = {{ enum = [hold, throw], default = hold }}
action.enum_descriptions.hold = \"Keeps it in hand.\"
action.enum_descriptions.throw = \"Throws it.\"
action.mapping.throw = $kind_{file}.part
other = {{ reference = $kind_0, optional = true }}
limit = ?$kind_{file}.limit
parts = ?$kind_{file}.part[]
by_name = {{ keys = {{ reference = $kind_0 }}, values = f32, optional = true }}

[$kind_{file}.part]
force = f32
force.description = \"Force of the throw.\"
bones = ?string[]

[$kind_{file}.limit]
@value = {{ any_of = [{{ enum = [none] }}, {{ type = u32, maximum = 100 }}] }}
"
  )
}

/// Reads each of `files` as a file of schemas.
fn read(files: &[String]) -> LtxSchemaReading {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  for file in files {
    reader.add_text("bench.schema.ltx", file);
  }

  reader.read()
}

fn bench_schema(criterion: &mut Criterion) {
  let files: Vec<String> = (0..FILES).map(render_file).collect();
  let reading: LtxSchemaReading = read(&files);

  assert!(reading.issues.is_empty(), "clean files");
  assert_eq!(reading.schemas.iter().count(), FILES * SCHEMAS, "every schema read");
  assert_eq!(
    read(&[LtxSchemaWriter::write(&reading.schemas)]).schemas,
    reading.schemas,
    "the written text reads back"
  );

  let mut group = criterion.benchmark_group("schema");

  group.throughput(Throughput::Elements((FILES * SCHEMAS) as u64));
  group.bench_function("read", |bencher| {
    bencher.iter(|| black_box(read(black_box(&files))));
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(LtxSchemaWriter::write(black_box(&reading.schemas))));
  });
  group.finish();
}

bench_main!(bench_schema);
