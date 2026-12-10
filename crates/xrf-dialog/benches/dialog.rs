//! What reading dialog files and describing a dialog with its lines cost, over files made here.
//!
//! A dialog file holds 400 dialogs of 12 phrases, each phrase with its text key, links on, and the preconditions,
//! actions and info portions a quest dialog carries: one modded `dialogs*.xml` at its largest. The project is 10 such
//! files of 40 dialogs under `configs\gameplay` and their lines in `configs\text\eng`, written under the generated test
//! resources and read through the filesystem's cache after the first open.

use std::fmt::Write;
use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_dialog::{DialogFile, DialogProject, DialogProjectLayout, DialogProjectMode};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

/// Phrases each dialog holds.
const PHRASES: usize = 12;

/// Dialog files of the project, and dialogs each holds.
const FILES: usize = 10;
const FILE_DIALOGS: usize = 40;

/// The dialogs `first` to `first + count` of a file, numbered across the project.
fn dialogs(first: usize, count: usize) -> String {
  let mut text: String = String::from("<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n<game_dialogs>\n");

  for dialog in first..first + count {
    write!(
      text,
      "  <dialog id=\"quest_{dialog}\">\n    <precondition>dialogs.is_not_wounded</precondition>\n    \
       <has_info>quest_{dialog}_started</has_info>\n    <phrase_list>\n"
    )
    .expect("a written dialog");

    for phrase in 0..PHRASES {
      write!(
        text,
        "      <phrase id=\"{phrase}\">\n        <text>quest_{dialog}_{phrase}</text>\n"
      )
      .expect("a phrase");

      if phrase + 1 < PHRASES {
        writeln!(text, "        <next>{}</next>", phrase + 1).expect("a link");
      }

      if phrase % 3 == 0 {
        writeln!(text, "        <action>dialogs_quest.give_reward_{phrase}</action>").expect("an action");
        writeln!(text, "        <give_info>quest_{dialog}_step_{phrase}</give_info>").expect("an info");
      }

      text.push_str("      </phrase>\n");
    }

    text.push_str("    </phrase_list>\n  </dialog>\n");
  }

  text.push_str("</game_dialogs>\n");
  text
}

/// Every line the project's dialogs name, as one English string table.
fn lines() -> String {
  let mut text: String = String::from("<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n<string_table>\n");

  for dialog in 0..FILES * FILE_DIALOGS {
    for phrase in 0..PHRASES {
      write!(
        text,
        "\t<string id=\"quest_{dialog}_{phrase}\">\n\t\t<text>Line {phrase} of quest {dialog}.</text>\n\t</string>\n"
      )
      .expect("a written line");
    }
  }

  text.push_str("</string_table>\n");
  text
}

fn tree() -> GeneratedTree {
  let tree: GeneratedTree = GeneratedTree::create("xrf_dialog/bench_project").expect("a tree root");

  for file in 0..FILES {
    tree
      .write(
        &format!("configs\\gameplay\\dialogs_{file}.xml"),
        dialogs(file * FILE_DIALOGS, FILE_DIALOGS),
      )
      .expect("a written dialog file");
  }

  tree
    .write("configs\\text\\eng\\st_dialogs.xml", lines())
    .expect("a written table");

  tree
}

fn bench_dialog(criterion: &mut Criterion) {
  let large: String = dialogs(0, 400);
  let tree: GeneratedTree = tree();
  let roots: XrayRoots = XrayRoots::one(tree.get_root().to_path_buf(), XrayMountMode::Directory);
  let layout: DialogProjectLayout = DialogProjectLayout::new(DialogProjectMode::Gamedata);
  let project: DialogProject = DialogProject::open(&roots, &layout).expect("a project");
  let addressed: Vec<(String, String)> = (0..100)
    .map(|index| {
      let dialog: usize = index * 4;

      (
        format!("configs\\gameplay\\dialogs_{}.xml", dialog / FILE_DIALOGS),
        format!("quest_{dialog}"),
      )
    })
    .collect();

  assert!(
    DialogFile::read_from_bytes(large.as_bytes())
      .expect("a dialog file")
      .get_issues()
      .is_empty(),
    "a clean file"
  );
  assert_eq!(project.sum_dialogs(), FILES * FILE_DIALOGS, "every dialog read");
  assert!(
    addressed
      .iter()
      .all(|(file, id)| project.describe_dialog(file, id, Some("eng")).is_some()),
    "every addressed dialog described"
  );

  let mut group = criterion.benchmark_group("dialog");

  group.throughput(Throughput::Elements(400));
  group.bench_function("file/read", |bencher| {
    bencher.iter(|| black_box(DialogFile::read_from_bytes(black_box(large.as_bytes())).expect("a dialog file")));
  });
  group.throughput(Throughput::Elements((FILES * FILE_DIALOGS) as u64));
  group.bench_function("project/open", |bencher| {
    bencher.iter(|| black_box(DialogProject::open(&roots, &layout).expect("a project")));
  });
  group.throughput(Throughput::Elements(addressed.len() as u64));
  group.bench_function("project/describe", |bencher| {
    bencher.iter(|| {
      addressed
        .iter()
        .filter_map(|(file, id)| project.describe_dialog(file, id, Some("eng")))
        .count()
    });
  });
  group.finish();
}

bench_main!(bench_dialog);
