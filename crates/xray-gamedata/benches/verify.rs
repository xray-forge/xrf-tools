//! Benchmarks opening a gamedata tree and running two of its checks, over a generated tree.
//!
//! The tree resembles a mid-sized weapon mod: `configs\system.ltx` includes 40 files of 10 weapons, each with a HUD
//! section and with its sounds and visual on disk, beside 400 inheriting item sections. Each check runs alone.

use std::fmt::Write;
use std::hint::black_box;

use xray_gamedata::{
  GamedataProject, GamedataProjectReadOptions, GamedataProjectVerifyOptions, GamedataVerificationReport,
  GamedataVerificationType,
};
use xrf_bench::{Criterion, bench_main};
use xrf_testing::GeneratedTree;

/// Number of weapon group files.
const GROUPS: usize = 40;
const WEAPONS: usize = 10;

/// Sounds every weapon names.
const SOUNDS: [&str; 5] = ["snd_draw", "snd_empty", "snd_holster", "snd_reload", "snd_shoot"];

fn group(tree: &GeneratedTree, group: usize) -> String {
  let mut text: String = String::new();

  for weapon in 0..WEAPONS {
    let name: String = format!("wpn_{group:02}_{weapon}");

    writeln!(text, "[{name}]\nclass = WP_AK74\nweapon_class = assault_rifle\n$schema = $item_weapon\nvisual = weapons\\{name}\\{name}\nhud = {name}_hud")
      .expect("a weapon");

    for sound in SOUNDS {
      writeln!(text, "{sound} = weapons\\{name}\\{sound}").expect("a sound");
      tree
        .write(&format!("sounds\\weapons\\{name}\\{sound}.ogg"), [0])
        .expect("a written sound");
    }

    writeln!(text, "\n[{name}_hud]\nitem_visual = weapons\\{name}\\{name}_hud\n").expect("a hud");
    writeln!(
      text,
      "[item_{group:02}_{weapon}]:base_item\ncost = {}\ninv_weight = 1.5\n",
      group * 100 + weapon
    )
    .expect("an item");

    for visual in [&name, &format!("{name}_hud")] {
      tree
        .write(&format!("meshes\\weapons\\{name}\\{visual}.ogf"), [0])
        .expect("a written visual");
    }
  }

  text
}

fn tree() -> GeneratedTree {
  let tree: GeneratedTree = GeneratedTree::create("xray_gamedata/bench_verify").expect("a tree root");
  let mut system: String = String::from("#include \"bases.ltx\"\n");

  tree
    .write(
      "configs\\bases.ltx",
      "[base_item]\nclass = II_ATTCH\ncost = 10\ninv_weight = 0.5\n",
    )
    .expect("written bases");

  for index in 0..GROUPS {
    tree
      .write(&format!("configs\\weapons\\group_{index:02}.ltx"), group(&tree, index))
      .expect("a written group");
    writeln!(system, "#include \"weapons\\group_{index:02}.ltx\"").expect("an include");
  }

  tree.write("configs\\system.ltx", system).expect("a written system");

  tree
}

fn options(check: GamedataVerificationType) -> GamedataProjectVerifyOptions {
  GamedataProjectVerifyOptions {
    checks: vec![check],
    ..Default::default()
  }
}

fn bench_verify(criterion: &mut Criterion) {
  let tree: GeneratedTree = tree();
  let read: GamedataProjectReadOptions = GamedataProjectReadOptions {
    root: tree.get_root().to_path_buf(),
    ..Default::default()
  };
  let project: GamedataProject = GamedataProject::open(&read).expect("a project");
  let weapons: GamedataVerificationReport = project
    .verify(&options(GamedataVerificationType::Weapons))
    .expect("a report");

  assert!(
    weapons
      .get_checks()
      .iter()
      .any(|check| check.get_summary().contains(&format!("{} weapons", GROUPS * WEAPONS))),
    "every weapon checked: {:?}",
    weapons
      .get_checks()
      .iter()
      .map(|check| check.get_summary())
      .collect::<Vec<_>>()
  );

  let mut group = criterion.benchmark_group("verify");

  group.sample_size(20);
  group.bench_function("open", |bencher| {
    bencher.iter(|| black_box(GamedataProject::open(black_box(&read)).expect("a project")));
  });

  for check in [GamedataVerificationType::Ltx, GamedataVerificationType::Weapons] {
    let options: GamedataProjectVerifyOptions = options(check);

    group.bench_function(format!("check/{check}"), |bencher| {
      bencher.iter(|| black_box(project.verify(black_box(&options)).expect("a report")));
    });
  }

  group.finish();
}

bench_main!(bench_verify);
