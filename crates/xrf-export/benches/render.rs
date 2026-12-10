//! What laying a manifest out costs in each published format, over as many externs as the engine declares.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_export::{
  ExternCallable, ExternDocumentation, ExternExport, ExternFormat, ExternManifest, ExternParameter, ExternValue,
};

/// Externs in the manifest, about what `xrf-engine` publishes.
const EXTERNS: usize = 1_000;

/// Namespaces the names are spread over.
const NAMESPACES: usize = 12;

/// Every tenth extern a value and the others callables, each documented as the engine documents its own.
fn export(index: usize) -> ExternExport {
  let doc: Option<ExternDocumentation> = Some(ExternDocumentation {
    description: Some(format!(
      "Gives item {index} to the actor & tells the player.\nSkips a \"dead\" one."
    )),
    returns: Some(String::from("Whether anything was given.")),
  });
  let source: String = format!("effects/effects_{}.ts", index % 40);

  if index.is_multiple_of(10) {
    return ExternExport::Value(ExternValue {
      doc,
      source,
      type_name: String::from("Record<EAchievement, () => boolean>"),
    });
  }

  ExternExport::Callable(ExternCallable {
    doc,
    params: ["actor", "npc", "parameters"]
      .iter()
      .map(|name| ExternParameter {
        doc: Some(format!("Takes the {name} of the scheme, where it has <one>.")),
        name: (*name).to_string(),
        optional: (*name == "parameters").then_some(true),
        type_name: String::from("LuaArray<Optional<GameObject>>"),
      })
      .collect(),
    returns: String::from("boolean"),
    source,
  })
}

fn bench_render(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("render");
  let manifest: ExternManifest = ExternManifest {
    exports: (0..EXTERNS)
      .map(|index| {
        (
          format!("namespace_{}.extern_{index}", index % NAMESPACES),
          export(index),
        )
      })
      .collect(),
  };

  assert_eq!(manifest.exports.len(), EXTERNS);

  for format in [ExternFormat::Json, ExternFormat::Xml, ExternFormat::Html] {
    let rendered: String = manifest.render(format, None).expect("the manifest renders");

    assert!(rendered.contains("namespace_1.extern_1"));

    group.throughput(Throughput::Bytes(rendered.len() as u64));
    group.bench_with_input(
      BenchmarkId::from_parameter(format.as_str()),
      &format,
      |bencher, &format| {
        bencher.iter(|| black_box(&manifest).render(format, None));
      },
    );
  }

  group.finish();
}

criterion_group!(benches, bench_render);
criterion_main!(benches);
