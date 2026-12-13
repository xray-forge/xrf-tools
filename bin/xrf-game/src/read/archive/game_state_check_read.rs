use std::hint::black_box;
use std::time::{Duration, Instant};

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::StateKeys;
use xrf_game_world::GameWorld;

use crate::read::archive::game_body_resources::GameBodyResources;
use crate::read::archive::game_state_check_part::GameStateCheckPart;
use crate::read::archive::game_state_check_report::GameStateCheckReport;
use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// `state_check`: copies the world as a save's snapshot would, timing it, then writes each archived part as a save and
/// reads it back strictly, so a part that does not come back the same, or a copy too slow for a tick, shows on a real
/// level. Unlike other reads it walks whole tables, a developer's check asked between ticks.
pub(crate) struct GameStateCheckRead;

impl GameStateCheckRead {
  fn read_millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
  }
}

impl GameRead for GameStateCheckRead {
  type Report = GameStateCheckReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStateCheckReport {
    let state: &GameState = stepper.get_state();
    let started: Instant = Instant::now();
    let copy: GameWorld<GameStores> = black_box(state.world.clone());
    let clone: Duration = started.elapsed();

    drop(copy);

    let world: &GameWorld<GameStores> = &state.world;
    let keys: StateKeys<'_> = StateKeys::default().with(&state.static_data.effects);
    let mut resources: GameBodyResources = GameBodyResources::of(&world.stores.bodies);

    GameStateCheckReport {
      tick: stepper.get_time().tick,
      objects: world.objects.get_records().len(),
      clone,
      parts: vec![
        GameStateCheckPart::check("objects", &world.objects, &keys, None),
        GameStateCheckPart::check("movers", &world.stores.movers, &keys, None),
        GameStateCheckPart::check("weapons", &world.stores.weapons, &keys, None),
        GameStateCheckPart::check("views", &world.stores.views, &keys, None),
        GameStateCheckPart::check("effects", &world.stores.effects, &keys, None),
        GameStateCheckPart::check("bodies", &world.stores.bodies, &keys, Some(&mut resources)),
      ],
    }
  }

  fn describe(report: GameStateCheckReport) -> ConsoleAnswer {
    let mut lines: Vec<String> = vec![format!(
      "Tick {}, {} objects: the world copies in {:.3} ms",
      report.tick,
      report.objects,
      Self::read_millis(report.clone)
    )];
    let mut is_failed: bool = false;

    for part in &report.parts {
      let verdict: String = match (&part.error, part.is_save_kept, part.is_digest_kept) {
        (Some(error), _, _) => format!("does not read back: {error}"),
        (None, false, _) => String::from("reads back writing another save"),
        (None, true, true) => String::from("reads back the same"),
        (None, true, false) => String::from("reads back the same save, its handles left for a load to make again"),
      };

      is_failed |= part.is_failed();
      lines.push(format!(
        "{}: {} bytes, written in {:.3} ms, read in {:.3} ms, {verdict}",
        part.name,
        part.bytes,
        Self::read_millis(part.encode),
        Self::read_millis(part.decode)
      ));
    }

    ConsoleAnswer { lines, is_failed }
  }
}
