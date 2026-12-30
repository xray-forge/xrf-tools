//! Cost of reading definition files and of checking them against their schemas.
//!
//! The files are shaped like a game's: 40 of them place 10,000 objects, each a position, a reference, a part under a
//! header of its own and a list of records on lines in braces, and a second layer patches one object in ten.

use std::fmt::Write;
use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_definition::{
  DefinitionIssues, DefinitionKindParts, DefinitionLayer, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading};

const FILES: usize = 40;
const OBJECTS: usize = 250;
const ITEMS: usize = 200;

const SCHEMAS: &str = "\
[$item]
@kind = item
cost = { type = u32, default = 0 }

[$object]
@kind = object
position = { type = vector, unit = metres }
rotation = ?vector
visual = ?string
action = { enum = [hold, light], default = hold }
action.mapping.light = $object.light
physics = ?$object.physics
loadout = ?$object.loadout[]

[$object.light]
range = { type = f32, exclusive_minimum = 0, unit = metres }
color = ?rgb

[$object.physics]
mass = { type = f32, minimum = 0 }
is_fixed = ?bool

[$object.loadout]
item = { reference = $item }
amount = { type = u32, minimum = 1, default = 1 }
bones = ?string[]
";

/// Renders the file of `file`, its objects named by it.
fn render_objects(file: usize) -> String {
  let mut text: String = String::new();

  for object in 0..OBJECTS {
    let item: usize = (file + object) % ITEMS;

    write!(
      text,
      "[object.level.file_{file}.object_{object}] ; one of many
position = {file}.5, -2.25, {object}.125
rotation = [0, 1.5, 0]
visual = dynamics\\boxes\\box_{item}
action = light
range = 2.5
color = 0.25, 0.5, 1

[object.level.file_{file}.object_{object}.physics]
mass = 12.5
is_fixed = false

[object.level.file_{file}.object_{object}.loadout]
1 = {{ item = item_{item}, amount = 2, bones = [head, neck] }}
2 = {{ item = item_0 }}

"
    )
    .expect("a string takes text");
  }

  text
}

/// Creates the layer of `files`, each named by its place.
fn create_layer(files: impl Iterator<Item = String>) -> DefinitionLayer {
  DefinitionLayer {
    files: files
      .enumerate()
      .map(|(index, text)| DefinitionSource {
        path: format!("file_{index:02}.ltx"),
        bytes: text.into_bytes(),
      })
      .collect(),
  }
}

fn bench_definition(criterion: &mut Criterion) {
  let items: String = (0..ITEMS)
    .map(|item| format!("[item.item_{item}]\ncost = {item}\n"))
    .collect();
  let patches: String = (0..FILES)
    .flat_map(|file| (0..OBJECTS).step_by(10).map(move |object| (file, object)))
    .map(|(file, object)| {
      format!("![object.level.file_{file}.object_{object}]\nrange = 4\n!visual\n>loadout = {{ item = item_1 }}\n")
    })
    .collect();
  let layers: [DefinitionLayer; 2] = [
    create_layer((0..FILES).map(render_objects).chain([items])),
    create_layer(std::iter::once(patches)),
  ];
  let bytes: usize = layers
    .iter()
    .flat_map(|layer| &layer.files)
    .map(|file| file.bytes.len())
    .sum();
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("bench.schema.ltx", SCHEMAS);

  let reading: LtxSchemaReading = reader.read();
  let kind_parts: DefinitionKindParts = DefinitionKindParts::from(&reading.schemas);
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let mut tree: DefinitionTree = DefinitionTree::read(&layers, &kind_parts, &mut issues);

  DefinitionTreeChecker::check(&mut tree, &reading.schemas, &mut issues);

  assert_eq!(tree.list_kind("object").count(), FILES * OBJECTS, "every object read");
  assert!(reading.issues.is_empty() && issues.is_empty(), "clean files");

  let mut group = criterion.benchmark_group("definition");

  group.sample_size(20);
  group.throughput(Throughput::Bytes(bytes as u64));
  group.bench_function("read", |bencher| {
    bencher.iter(|| {
      let mut issues: DefinitionIssues = DefinitionIssues::default();

      black_box(DefinitionTree::read(black_box(&layers), &kind_parts, &mut issues))
    });
  });
  group.bench_function("check", |bencher| {
    bencher.iter(|| {
      let mut issues: DefinitionIssues = DefinitionIssues::default();

      DefinitionTreeChecker::check(black_box(&mut tree), &reading.schemas, &mut issues);

      black_box(issues)
    });
  });
  group.finish();
}

bench_main!(bench_definition);
