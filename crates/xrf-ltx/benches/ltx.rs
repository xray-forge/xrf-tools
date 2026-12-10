//! What a resolved config costs: reading one, flattening its inheritance, resolving a tree of them, looking fields up
//! and writing one back.

use std::hint::black_box;
use std::path::PathBuf;

use xrf_bench::{BenchCalls, BenchCorpus, BenchmarkId, Criterion, SyntheticConfig, Throughput, bench_main};
use xrf_extension::XrayExtension;
use xrf_ltx::Ltx;
use xrf_testing::GeneratedTree;

/// Section counts to generate, spanning a single config up to a large one.
const SECTION_COUNTS: [usize; 3] = [64, 512, 4096];

/// A config whose sections form `sections` chains of four, so inheritance has real work to flatten: a resolved section
/// copies every ancestor's fields in turn.
fn synthetic_inheritance_config(sections: usize) -> String {
  let mut text: String = String::new();

  for section in 0..sections {
    text.push_str(&format!("[base_{section:05}]\n"));

    for field in 0..SyntheticConfig::FIELDS {
      text.push_str(&format!("field_{field:02} = value_{section:05}_{field:02}_padding\n"));
    }

    for generation in 1..4 {
      let parent: String = if generation == 1 {
        format!("base_{section:05}")
      } else {
        format!("child_{section:05}_{}", generation - 1)
      };

      text.push_str(&format!("\n[child_{section:05}_{generation}]:{parent}\n"));
      text.push_str(&format!("own_{generation} = value_{section:05}_{generation}\n"));
    }

    text.push('\n');
  }

  text
}

/// Every `.ltx` of the corpus that parses on its own, since timing a refusal would report a rate no read achieves.
fn corpus_texts() -> Vec<String> {
  BenchCorpus::read_files(|path| path.to_str().is_some_and(|name| XrayExtension::Ltx.matches(name)))
    .into_iter()
    // Lossy: a corpus carries Windows-1251 configs, and re-encoding them here would measure the encoder.
    .map(|file| String::from_utf8_lossy(&file.bytes).into_owned())
    .filter(|text| Ltx::read_from_str(text).is_ok())
    .collect()
}

/// One field looked up by its section's name and its own.
struct Lookup {
  section: String,
  key: String,
}

/// Writes a tree of one entry point over `files` wildcard-included section files, and answers the entry point.
fn synthetic_tree(files: usize) -> PathBuf {
  let tree: GeneratedTree = GeneratedTree::create(&format!("ltx_bench_tree/{files}")).expect("tree root");

  for file in 0..files {
    let mut text: String = format!("[file_{file:04}_base]\n");

    for field in 0..SyntheticConfig::FIELDS {
      text.push_str(&format!("field_{field:02} = value_{file:04}_{field:02}_padding\n"));
    }

    text.push_str(&format!("\n[file_{file:04}_child]:file_{file:04}_base\nown = {file}\n"));

    tree
      .write(&format!("sections\\section_{file:04}.ltx"), text)
      .expect("section file");
  }

  tree
    .write("system.ltx", "#include \"sections\\section_*.ltx\"\n")
    .expect("entry point")
}

fn bench_read(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("ltx/read");

  for sections in SECTION_COUNTS {
    let text: String = SyntheticConfig::render(sections);

    assert_eq!(
      Ltx::read_from_str(&text).expect("the generated config to read").len(),
      sections
    );

    group.throughput(Throughput::Bytes(text.len() as u64));
    group.bench_with_input(BenchmarkId::new("synthetic", sections), &text, |bencher, text| {
      bencher.iter(|| black_box(Ltx::read_from_str(black_box(text))));
    });
  }

  let files: Vec<String> = corpus_texts();

  if !files.is_empty() {
    let bytes: usize = files.iter().map(String::len).sum();

    group.throughput(Throughput::Bytes(bytes as u64));
    group.bench_with_input(BenchmarkId::new("corpus", files.len()), &files, |bencher, files| {
      bencher.iter(|| BenchCalls::run_each(files, |text| Ltx::read_from_str(text).expect("a corpus file to read")));
    });
  }

  group.finish();
}

fn bench_resolve(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("ltx/resolve");

  for sections in SECTION_COUNTS {
    let text: String = synthetic_inheritance_config(sections);
    let parsed: Ltx = Ltx::read_from_str(&text).expect("the generated chains to read");
    let inherited: Ltx = parsed
      .clone()
      .into_inherited()
      .expect("the generated chains to resolve");

    assert_eq!(
      inherited
        .section(&format!("child_{:05}_3", sections - 1))
        .expect("the last chain's leaf")
        .len(),
      SyntheticConfig::FIELDS + 3,
      "a leaf to hold its base's fields and each generation's own"
    );

    group.throughput(Throughput::Bytes(text.len() as u64));
    group.bench_with_input(BenchmarkId::new("inherit", sections), &parsed, |bencher, parsed| {
      // Cloned per iteration because flattening consumes the config; the clone is inside the measurement, so this is
      // an upper bound on the pass rather than the pass alone.
      bencher.iter(|| black_box(black_box(parsed).clone().into_inherited()));
    });
  }

  // What a project pass does per entry point: list the wildcard, read and decode each file, merge, then inherit.
  for files in [16, 128] {
    let entry: PathBuf = synthetic_tree(files);

    assert_eq!(
      Ltx::read_from_file_standard(&entry)
        .expect("the generated tree to resolve")
        .len(),
      files * 2
    );

    group.throughput(Throughput::Elements(files as u64));
    group.bench_with_input(BenchmarkId::new("tree", files), &entry, |bencher, entry| {
      bencher.iter(|| black_box(Ltx::read_from_file_standard(black_box(entry))));
    });
  }

  group.finish();
}

fn bench_use(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("ltx");
  let sections: usize = 4096;
  let ltx: Ltx = Ltx::read_from_str(&SyntheticConfig::render(sections)).expect("the generated config to read");
  let lookups: Vec<Lookup> = (0..sections)
    .map(|section| Lookup {
      section: format!("sect_{section:05}"),
      key: format!("field_{:02}", section % SyntheticConfig::FIELDS),
    })
    .collect();

  assert!(
    lookups
      .iter()
      .all(|lookup| ltx.get_from(&lookup.section, &lookup.key).is_some()),
    "every lookup to find its field"
  );

  // One field of every section, by name, as a reader of a resolved config asks.
  group.throughput(Throughput::Elements(lookups.len() as u64));
  group.bench_function(BenchmarkId::new("get_from", sections), |bencher| {
    bencher.iter(|| {
      for lookup in &lookups {
        black_box(ltx.get_from(black_box(&lookup.section), black_box(&lookup.key)));
      }
    });
  });

  let bytes: Vec<u8> = ltx.write_to_bytes().expect("the config to write");

  assert_eq!(
    Ltx::read_from_str(&String::from_utf8_lossy(&bytes))
      .expect("the written config to read")
      .len(),
    sections
  );

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function(BenchmarkId::new("write_to_bytes", sections), |bencher| {
    bencher.iter(|| black_box(black_box(&ltx).write_to_bytes()));
  });

  group.finish();
}

bench_main!(bench_read, bench_resolve, bench_use);
