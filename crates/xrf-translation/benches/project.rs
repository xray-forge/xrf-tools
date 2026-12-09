//! What verifying and describing a translation project costs, over trees made here.
//!
//! The sources are 60 JSON files of 300 ids each, every id written in all eight languages, about a large mod's
//! `translations`. The game tables are the same 60 files' English, as `configs\text\eng` string tables. Both trees are
//! written under the generated test resources and read through the filesystem's cache after the first run.

use std::fmt::Write;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_testing::GeneratedResources;
use xrf_translation::{
  TranslationGamedataReader, TranslationLanguage, TranslationSourceReader, TranslationVerifier,
  TranslationVerifyOptions,
};
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch};

/// Source files, and ids each holds.
const FILES: usize = 60;
const IDS: usize = 300;

const LANGUAGES: [&str; 8] = ["eng", "fra", "ger", "ita", "pol", "rus", "spa", "ukr"];

fn write(root: &Path, relative: &str, contents: &str) {
  let path: PathBuf = root.join(relative);

  fs::create_dir_all(path.parent().expect("a file sits in a directory")).expect("a creatable directory");
  fs::write(path, contents).expect("a writable file");
}

fn source(file: usize) -> String {
  let mut text: String = String::from("{\n");

  for id in 0..IDS {
    writeln!(text, "  \"st_{file}_{id}\": {{").expect("an id");

    for (index, language) in LANGUAGES.iter().enumerate() {
      let comma: &str = if index + 1 < LANGUAGES.len() { "," } else { "" };

      writeln!(text, "    \"{language}\": \"Text {id} of file {file}.\"{comma}").expect("a variant");
    }

    text.push_str(if id + 1 < IDS { "  },\n" } else { "  }\n" });
  }

  text.push_str("}\n");
  text
}

fn table(file: usize) -> String {
  let mut text: String = String::from("<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n<string_table>\n");

  for id in 0..IDS {
    write!(
      text,
      "\t<string id=\"st_{file}_{id}\">\n\t\t<text>Text {id} of file {file}.</text>\n\t</string>\n"
    )
    .expect("a written string");
  }

  text.push_str("</string_table>\n");
  text
}

fn tree() -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir("xrf_translation/bench_project").expect("a tree root");

  for file in 0..FILES {
    write(&root, &format!("translations/st_file_{file}.json"), &source(file));
    write(&root, &format!("configs/text/eng/st_file_{file}.xml"), &table(file));
  }

  root
}

fn options() -> TranslationVerifyOptions {
  TranslationVerifyOptions {
    job: Default::default(),
    is_strict: false,
    listener: None,
    language: TranslationLanguage::All,
    is_detailed: false,
  }
}

fn bench_project(criterion: &mut Criterion) {
  let root: PathBuf = tree();
  let roots: XrayRoots = XrayRoots::one(root, XrayMountMode::Directory);
  let search: XraySearch = roots.to_search_plan().expect("a plan").open().expect("a search");
  let verified =
    TranslationVerifier::verify_roots_in(&search, Some("translations"), &options()).expect("a verification");

  assert_eq!(verified.missing_translations_count, 0, "every id translated");
  assert_eq!(
    verified.checked_translations_count as usize,
    FILES * IDS,
    "every id checked"
  );

  let mut group = criterion.benchmark_group("project");

  group.throughput(Throughput::Elements((FILES * IDS) as u64));
  group.bench_function("verify", |bencher| {
    bencher.iter(|| {
      black_box(
        TranslationVerifier::verify_roots_in(&search, Some("translations"), &options()).expect("a verification"),
      )
    });
  });
  group.bench_function("describe/sources", |bencher| {
    bencher
      .iter(|| black_box(TranslationSourceReader::read_in(&search, &roots, "translations").expect("a descriptor")));
  });
  group.bench_function("describe/tables", |bencher| {
    bencher
      .iter(|| black_box(TranslationGamedataReader::read_in(&search, &roots, "configs\\text").expect("a descriptor")));
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_project
}
criterion_main!(benches);
