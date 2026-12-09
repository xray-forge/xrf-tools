//! What opening a game data tree and two of its checks cost, over a tree made here.
//!
//! The tree is `configs\system.ltx` including 40 group files of 10 weapons each, every weapon with its HUD section and
//! the five sounds and the visual it names on disk, beside 400 inheriting item sections: a mid-sized mod's weapon pack.
//! Each check runs alone, as `gamedata verify --checks <name>` runs it; the whole-tree figures on shipped trees are the
//! records under `benchmarks/xrf-gamedata/`.

use std::fmt::Write;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_gamedata::{
  GamedataProject, GamedataProjectReadOptions, GamedataProjectVerifyOptions, GamedataVerificationReport,
  GamedataVerificationType,
};
use xrf_testing::GeneratedResources;

/// Group files, and weapons each holds.
const GROUPS: usize = 40;
const WEAPONS: usize = 10;

/// The sounds every weapon names.
const SOUNDS: [&str; 5] = ["snd_draw", "snd_empty", "snd_holster", "snd_reload", "snd_shoot"];

fn write(root: &Path, relative: &str, contents: &[u8]) {
  let path: PathBuf = root.join(relative);

  fs::create_dir_all(path.parent().expect("a file sits in a directory")).expect("a creatable directory");
  fs::write(path, contents).expect("a writable file");
}

fn group(root: &Path, group: usize) -> String {
  let mut text: String = String::new();

  for weapon in 0..WEAPONS {
    let name: String = format!("wpn_{group:02}_{weapon}");

    writeln!(text, "[{name}]\nclass = WP_AK74\nweapon_class = assault_rifle\n$scheme = $item_weapon\nvisual = weapons\\{name}\\{name}\nhud = {name}_hud")
      .expect("a weapon");

    for sound in SOUNDS {
      writeln!(text, "{sound} = weapons\\{name}\\{sound}").expect("a sound");
      write(root, &format!("sounds/weapons/{name}/{sound}.ogg"), &[0]);
    }

    writeln!(text, "\n[{name}_hud]\nitem_visual = weapons\\{name}\\{name}_hud\n").expect("a hud");
    writeln!(
      text,
      "[item_{group:02}_{weapon}]:base_item\ncost = {}\ninv_weight = 1.5\n",
      group * 100 + weapon
    )
    .expect("an item");
    write(root, &format!("meshes/weapons/{name}/{name}.ogf"), &[0]);
    write(root, &format!("meshes/weapons/{name}/{name}_hud.ogf"), &[0]);
  }

  text
}

fn tree() -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir("xrf_gamedata/bench_verify").expect("a tree root");
  let mut system: String = String::from("#include \"bases.ltx\"\n");

  write(
    &root,
    "configs/bases.ltx",
    b"[base_item]\nclass = II_ATTCH\ncost = 10\ninv_weight = 0.5\n",
  );

  for index in 0..GROUPS {
    write(
      &root,
      &format!("configs/weapons/group_{index:02}.ltx"),
      group(&root, index).as_bytes(),
    );
    writeln!(system, "#include \"weapons\\group_{index:02}.ltx\"").expect("an include");
  }

  write(&root, "configs/system.ltx", system.as_bytes());

  root
}

fn options(check: GamedataVerificationType) -> GamedataProjectVerifyOptions {
  GamedataProjectVerifyOptions {
    checks: vec![check],
    ..Default::default()
  }
}

fn bench_verify(criterion: &mut Criterion) {
  let root: PathBuf = tree();
  let read: GamedataProjectReadOptions = GamedataProjectReadOptions {
    root,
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

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_verify
}
criterion_main!(benches);
