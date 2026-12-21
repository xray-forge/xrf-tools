//! What changing one file in place costs, from its text to its text again: opening it alone, one field, and one in each
//! of its sections, set where a line holds it or added where none does.

use std::hint::black_box;

use xrf_bench::{BenchmarkId, Criterion, SyntheticConfig, Throughput, bench_main};
use xrf_ltx::{Ltx, LtxSourceEditor};

/// Section counts one edit is made in, spanning a single config up to a large one.
const SECTION_COUNTS: [usize; 3] = [64, 512, 4096];

/// Section counts every section is edited in.
const EDITED_SECTION_COUNTS: [usize; 2] = [64, 512];

/// The text `sections` hold once `key` is `value` in each of them.
fn edit(text: &str, sections: &[String], key: &str) -> String {
  let mut editor: LtxSourceEditor = LtxSourceEditor::new(text).expect("the generated config to parse");

  for section in sections {
    editor.set(section, key, "changed").expect("a section to edit");
  }

  editor.get_text()
}

fn list_sections(count: usize) -> Vec<String> {
  (0..count).map(|section| format!("sect_{section:05}")).collect()
}

/// Requires the edit to say what was asked, and to leave the rest of the file at its length.
fn require_edited(text: &str, sections: &[String], key: &str) {
  let edited: String = edit(text, sections, key);
  let config: Ltx = Ltx::read_from_str(&edited).expect("the edited config to parse");

  assert!(
    sections
      .iter()
      .all(|section| config.get_from(section, key) == Some("changed")),
    "every section holds {key}"
  );
  assert!(edited.lines().count() - text.lines().count() <= sections.len());
}

fn bench_editing(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("editing");

  for count in SECTION_COUNTS {
    let text: String = SyntheticConfig::render(count);
    let last: Vec<String> = list_sections(count).split_off(count - 1);

    assert_eq!(edit(&text, &[], ""), text, "an opened file reads as it was");
    require_edited(&text, &last, "field_05");

    group.throughput(Throughput::Bytes(text.len() as u64));

    for (name, sections) in [("open", &[][..]), ("set_one", &last[..])] {
      group.bench_with_input(BenchmarkId::new(name, count), &text, |bencher, text| {
        bencher.iter(|| black_box(edit(black_box(text), sections, "field_05")));
      });
    }
  }

  group.sample_size(10);

  for count in EDITED_SECTION_COUNTS {
    let text: String = SyntheticConfig::render(count);
    let sections: Vec<String> = list_sections(count);

    group.throughput(Throughput::Elements(count as u64));

    for (name, key) in [("set_every_section", "field_05"), ("add_to_every_section", "added")] {
      require_edited(&text, &sections, key);

      group.bench_with_input(BenchmarkId::new(name, count), &text, |bencher, text| {
        bencher.iter(|| black_box(edit(black_box(text), &sections, key)));
      });
    }
  }

  group.finish();
}

bench_main!(bench_editing);
