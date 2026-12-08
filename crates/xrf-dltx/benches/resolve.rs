//! What resolving a root and the mod files that patch it costs under DLTX, with and without field provenance.

use std::hint::black_box;
use std::sync::Arc;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_collections::HashMap;
use xrf_dltx::DltxDialect;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxDialect, LtxDocument, LtxDocumentSource, LtxResolution, LtxResolveRequest};

/// Sections the base root declares, about a weapon and item tree.
const SECTION_COUNT: usize = 2048;

/// Fields per base section, near what weapon sections carry.
const FIELDS_PER_SECTION: usize = 12;

/// Mod files patching the root, each its own share of the sections.
const MOD_COUNT: usize = 8;

/// Shared parents in the inherited tree, each the base of its share of the sections, as weapon classes are.
const PARENT_COUNT: usize = 64;

/// Configs held in memory, every one in the root directory, as a mod's loose files beside `system.ltx`.
struct MemorySource {
  documents: HashMap<String, Arc<LtxDocument>>,
}

impl MemorySource {
  fn new(files: &[NamedText]) -> Self {
    Self {
      documents: files
        .iter()
        .map(|file| {
          let document: LtxDocument = Ltx::read_document_from_str(&file.text).expect("a generated config to parse");

          (file.name.clone(), Arc::new(document))
        })
        .collect(),
    }
  }
}

impl LtxDocumentSource for MemorySource {
  fn read_document(&self, logical_path: &str) -> XrfResult<Option<Arc<LtxDocument>>> {
    Ok(self.documents.get(logical_path).cloned())
  }

  fn resolve_include(&self, directory: &str, statement: &str) -> XrfResult<Vec<String>> {
    Ok(vec![if directory.is_empty() {
      String::from(statement)
    } else {
      format!("{directory}\\{statement}")
    }])
  }

  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>> {
    // Sorted, as the engine's file table is, so the patch order is the names' order.
    let mut names: Vec<String> = if directory.is_empty() {
      self.documents.keys().cloned().collect()
    } else {
      Vec::new()
    };

    names.sort();

    Ok(names)
  }
}

/// A file's name and text.
struct NamedText {
  name: String,
  text: String,
}

/// The base root and its mod files: each mod overrides a field of its share of the sections, appends to a list, and
/// deletes a field.
fn patched_tree() -> Vec<NamedText> {
  let mut base: String = String::new();

  for section in 0..SECTION_COUNT {
    base.push_str(&format!("[wpn_{section:05}]\nammo_class = ammo_a, ammo_b\n"));

    for field in 0..FIELDS_PER_SECTION {
      base.push_str(&format!("field_{field:02} = value_{section:05}_{field:02}\n"));
    }
  }

  let mut files: Vec<NamedText> = vec![NamedText {
    name: String::from("system.ltx"),
    text: base,
  }];

  for patch in 0..MOD_COUNT {
    let mut text: String = String::new();

    for section in (patch..SECTION_COUNT).step_by(MOD_COUNT) {
      text.push_str(&format!(
        "![wpn_{section:05}]\nfield_00 = patched_{patch}\n>ammo_class = ammo_{patch}\n!field_01\n"
      ));
    }

    files.push(NamedText {
      name: format!("mod_system_patch_{patch}.ltx"),
      text,
    });
  }

  files
}

/// A root whose sections inherit through two levels, the shape of a weapon tree: one common base, a parent per class
/// over it, and each section over one class, writing a few fields of its own and replacing one it inherits.
fn inherited_tree() -> Vec<NamedText> {
  let mut text: String = String::from("[weapon_base]\n");

  for field in 0..FIELDS_PER_SECTION * 2 {
    text.push_str(&format!("common_{field:02} = common_value_{field:02}\n"));
  }

  for parent in 0..PARENT_COUNT {
    text.push_str(&format!("[class_{parent:02}]:weapon_base\n"));

    for field in 0..FIELDS_PER_SECTION / 2 {
      text.push_str(&format!("class_{field:02} = class_value_{parent:02}_{field:02}\n"));
    }
  }

  for section in 0..SECTION_COUNT {
    text.push_str(&format!(
      "[wpn_{section:05}]:class_{:02}\ncommon_00 = own_{section:05}\n",
      section % PARENT_COUNT
    ));

    for field in 0..FIELDS_PER_SECTION / 2 {
      text.push_str(&format!("field_{field:02} = value_{section:05}_{field:02}\n"));
    }
  }

  vec![NamedText {
    name: String::from("system.ltx"),
    text,
  }]
}

fn bench_resolve(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("dltx/resolve");
  let source: MemorySource = MemorySource::new(&patched_tree());
  let resolved: LtxResolution = DltxDialect
    .resolve("system.ltx", &source, LtxResolveRequest::plain())
    .expect("the patched tree to resolve");
  let section = resolved.ltx.section("wpn_00003").expect("a patched section");

  assert_eq!(resolved.ltx.len(), SECTION_COUNT);
  assert_eq!(section.get("field_00"), Some("patched_3"));
  assert_eq!(section.get("ammo_class"), Some("ammo_a,ammo_b,ammo_3"));
  assert_eq!(section.get("field_01"), None);

  group.throughput(Throughput::Elements(SECTION_COUNT as u64));

  group.bench_function(BenchmarkId::new("plain", SECTION_COUNT), |bencher| {
    bencher.iter(|| black_box(DltxDialect.resolve(black_box("system.ltx"), &source, LtxResolveRequest::plain())));
  });
  // What a caller asking where each field came from adds: the walk records origins and folds them into a map.
  group.bench_function(BenchmarkId::new("with_provenance", SECTION_COUNT), |bencher| {
    bencher
      .iter(|| black_box(DltxDialect.resolve(black_box("system.ltx"), &source, LtxResolveRequest::with_provenance())));
  });

  // What inheritance costs: every section folds in its parents' fields, which the patched tree never asks for.
  let inherited: MemorySource = MemorySource::new(&inherited_tree());
  let resolved: LtxResolution = DltxDialect
    .resolve("system.ltx", &inherited, LtxResolveRequest::plain())
    .expect("the inherited tree to resolve");
  let section = resolved.ltx.section("wpn_00065").expect("an inheriting section");

  assert_eq!(resolved.ltx.len(), SECTION_COUNT + PARENT_COUNT + 1);
  assert_eq!(section.get("common_00"), Some("own_00065"));
  assert_eq!(section.get("common_01"), Some("common_value_01"));
  assert_eq!(section.get("class_00"), Some("class_value_01_00"));
  assert_eq!(section.len(), FIELDS_PER_SECTION * 2 + FIELDS_PER_SECTION / 2 * 2);

  group.bench_function(BenchmarkId::new("inherited", SECTION_COUNT), |bencher| {
    bencher.iter(|| black_box(DltxDialect.resolve(black_box("system.ltx"), &inherited, LtxResolveRequest::plain())));
  });

  group.finish();
}

criterion_group!(benches, bench_resolve);
criterion_main!(benches);
