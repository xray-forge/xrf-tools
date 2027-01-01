//! Times a tick of the whole game with a crowd walking, wearing and carrying items, holding rifles, packed together,
//! launched into the air and knocked down, on a generated map as large as several shipped levels.
//!
//! The time of each system and of the frame built after the tick is printed beside the tick. The creatures have no
//! motions, since a tick poses only those shot at or down. Ticks run back to back rather than at the game's rate: on an
//! otherwise idle machine a tick waited for costs several times as much, because the processor clocks down.

#![expect(
  clippy::print_stderr,
  reason = "what each system took is told beside the tick, where Criterion writes its own notes"
)]

mod crowd_gear;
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

/// Crowd sizes: more than a shipped level keeps online, and the size of a far larger map.
const CROWDS: [u16; 2] = [300, 1_000];

/// Creatures launched at once from standing, as by one great blast.
const LAUNCHED: u16 = 100;

/// Creatures knocked down at once, as many people as the game allows.
const FALLING: u16 = 23;

/// Ticks between two launches of a crowd: one second, half of it in the air.
const LAUNCH_TICKS: u64 = 100;

/// Ticks a throw is timed over: 1.5 seconds, in which most creatures come to rest.
const THROW_TICKS: u32 = 150;

/// Times a tick of `scene`, launching every creature again each `launched` ticks.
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

/// Times the tick that takes the commands of `throw`, and the mean tick after it.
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

  let mut carrying: CrowdScene = CrowdScene::carrying(&level, CROWDS[0]);

  assert_eq!(
    carrying.count_geared(),
    usize::from(CROWDS[0]),
    "everybody wears the gear"
  );
  bench_ticks(criterion, &format!("carrying/{}", CROWDS[0]), &mut carrying, None);

  carrying.arm();
  assert_eq!(
    carrying.count_armed(),
    usize::from(CROWDS[0]),
    "everybody holds a rifle"
  );
  assert!(carrying.count_moving() > usize::from(CROWDS[0]) / 2, "most walk");
  bench_ticks(criterion, &format!("armed/{}", CROWDS[0]), &mut carrying, None);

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
