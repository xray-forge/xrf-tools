//! What a tick of the whole game costs with a crowd on it: walking about, packed together, in the air, and thrown to
//! the ground limp, over a map made here as large as several shipped levels together.
//!
//! What each system took is told beside the tick. The creatures have no motions, since a tick poses only those shot at
//! or down. Ticks run back to back, not a hundredth of a second apart as the game's do: beside a thread as busy as one
//! that renders, a tick waited for costs about the same, while on a machine otherwise idle it costs several times as
//! much, the processor having clocked down, which says nothing of a game that needs the time.

#![expect(
  clippy::print_stderr,
  reason = "what each system took is told beside the tick, where Criterion writes its own notes"
)]

mod crowd_level;
mod crowd_person;
mod crowd_save;
mod crowd_scene;
mod tick_times;

use std::time::Duration;

use xrf_bench::{Criterion, bench_main};
use xrf_game_state::GameCommand;

use crate::crowd_level::CrowdLevel;
use crate::crowd_save::CrowdSave;
use crate::crowd_scene::CrowdScene;
use crate::tick_times::TickTimes;

/// Creatures of the crowds: more than a shipped level keeps online, and what a far larger map would.
const CROWDS: [u16; 2] = [300, 1_000];

/// Creatures launched at once from standing still, as by one great blast.
const LAUNCHED: u16 = 100;

/// Creatures falling limp at once, as many people as the game lets.
const FALLING: u16 = 23;

/// Ticks between two launches of a crowd: a second, half of it in the air.
const LAUNCH_TICKS: u64 = 100;

/// Ticks a throw is timed over: a second and a half, in which most come to rest.
const THROW_TICKS: u32 = 150;

/// Times a tick of `scene`, launching everybody again every `launched` ticks.
fn bench_ticks(criterion: &mut Criterion, name: &str, scene: &mut CrowdScene, launched: Option<u64>) {
  let mut group = criterion.benchmark_group("tick");
  let mut times: TickTimes = TickTimes::new();

  group.sample_size(20);
  group.bench_function(name, |bencher| {
    bencher.iter_custom(|ticks| {
      (0..ticks)
        .map(|_| {
          let is_launched: bool = launched.is_some_and(|every| scene.get_tick().is_multiple_of(every));

          times.time(
            scene,
            if is_launched {
              scene.launch(u16::MAX)
            } else {
              Vec::new()
            },
          )
        })
        .sum()
    });
  });
  group.finish();
  times.tell(&format!("tick/{name}"));
}

/// Times the tick some of `scene` are thrown at by the commands `throw` gives, and the mean tick after it.
fn bench_throw(
  criterion: &mut Criterion,
  name: &str,
  scene: &mut CrowdScene,
  throw: impl Fn(&CrowdScene) -> Vec<GameCommand>,
) {
  let standing: CrowdSave = scene.save();
  let mut group = criterion.benchmark_group("throw");
  let mut first: TickTimes = TickTimes::new();
  let mut after: TickTimes = TickTimes::new();

  group.sample_size(10);
  group.bench_function(format!("{name}/first_tick"), |bencher| {
    bencher.iter_custom(|throws| {
      (0..throws)
        .map(|_| {
          scene.load(&standing);
          first.time(scene, throw(scene))
        })
        .sum()
    });
  });
  group.bench_function(format!("{name}/after"), |bencher| {
    bencher.iter_custom(|throws| {
      (0..throws)
        .map(|_| {
          scene.load(&standing);
          scene.step(throw(scene));

          (0..THROW_TICKS)
            .map(|_| after.time(scene, Vec::new()))
            .sum::<Duration>()
            / THROW_TICKS
        })
        .sum()
    });
  });
  group.finish();
  first.tell(&format!("throw/{name}/first_tick"));
  after.tell(&format!("throw/{name}/after"));
}

fn bench_crowds(criterion: &mut Criterion) {
  let level: CrowdLevel = CrowdLevel::render();

  for count in CROWDS {
    let mut walking: CrowdScene = CrowdScene::walking(&level, count);

    assert!(walking.count_moving() > usize::from(count) / 2, "most walk");
    bench_ticks(criterion, &format!("walking/{count}"), &mut walking, None);
    bench_ticks(
      criterion,
      &format!("launched/{count}"),
      &mut walking,
      Some(LAUNCH_TICKS),
    );

    let mut packed: CrowdScene = CrowdScene::packed(&level, count);

    assert!(packed.count_moving() > usize::from(count) / 4, "many push on");
    bench_ticks(criterion, &format!("packed/{count}"), &mut packed, None);
  }

  let mut throng: CrowdScene = CrowdScene::packed(&level, CROWDS[0]);
  let standing: CrowdSave = throng.save();

  throng.step(throng.knock_down(FALLING));
  assert_eq!(
    throng.count_down(),
    usize::from(FALLING),
    "everybody knocked down falls"
  );
  throng.load(&standing);

  bench_throw(criterion, &format!("launched/{LAUNCHED}"), &mut throng, |scene| {
    scene.launch(LAUNCHED)
  });
  bench_throw(criterion, &format!("falling/{FALLING}"), &mut throng, |scene| {
    scene.knock_down(FALLING)
  });
}

bench_main!(bench_crowds);
