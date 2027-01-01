use std::time::{Duration, Instant};

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_serialization::StateKeys;
use xrf_game_state::{GameSaved, GameState, GameStores};
use xrf_game_world::GameWorld;

use crate::read::game_read::GameRead;
use crate::read::state_check::game_body_resources::GameBodyResources;
use crate::read::state_check::game_state_check_part::GameStateCheckPart;
use crate::read::state_check::game_state_check_report::GameStateCheckReport;

/// Read of `state_check`. It takes a save's snapshot and times it, then writes every part and reads it back strictly.
/// This shows parts that change in a save, and a snapshot too slow for a tick.
///
/// Unlike other reads, it walks whole tables on the loop thread.
pub(crate) struct GameStateCheckRead;

impl GameStateCheckRead {
  /// Checks every part of `saved` on its own, through `keys`. Every field is named, so a part added to a save does not
  /// compile until it is checked here.
  pub(crate) fn check_parts(saved: &GameSaved, keys: &StateKeys<'_>) -> Vec<GameStateCheckPart> {
    let GameSaved {
      world:
        GameWorld {
          objects,
          player,
          random,
          stores:
            GameStores {
              intents,
              requests,
              movers,
              character_bodies,
              knockdowns,
              stamina,
              inventory,
              weapons,
              bullets,
              projectiles,
              rigid_bodies,
              explosions,
              health,
              attributes,
              effects,
              effect_requests,
              views,
              attacks,
              staggers,
              memories,
              scripts,
              last_steps,
              navigation,
              alife,
              animation,
              bodies,
              volumes,
              corpses,
              factions,
            },
        },
      progress,
      rules,
      level,
    } = saved;
    let mut resources: GameBodyResources = GameBodyResources::of(bodies);

    vec![
      GameStateCheckPart::check("objects", objects, keys, None),
      GameStateCheckPart::check("player", player, keys, None),
      GameStateCheckPart::check("random", random, keys, None),
      GameStateCheckPart::check("intents", intents, keys, None),
      GameStateCheckPart::check("requests", requests, keys, None),
      GameStateCheckPart::check("movers", movers, keys, None),
      GameStateCheckPart::check("character_bodies", character_bodies, keys, None),
      GameStateCheckPart::check("knockdowns", knockdowns, keys, None),
      GameStateCheckPart::check("stamina", stamina, keys, None),
      GameStateCheckPart::check("inventory", inventory, keys, None),
      GameStateCheckPart::check("weapons", weapons, keys, None),
      GameStateCheckPart::check("bullets", bullets, keys, None),
      GameStateCheckPart::check("projectiles", projectiles, keys, None),
      GameStateCheckPart::check("rigid_bodies", rigid_bodies, keys, None),
      GameStateCheckPart::check("explosions", explosions, keys, None),
      GameStateCheckPart::check("health", health, keys, None),
      GameStateCheckPart::check("attributes", attributes, keys, None),
      GameStateCheckPart::check("effects", effects, keys, None),
      GameStateCheckPart::check("effect_requests", effect_requests, keys, None),
      GameStateCheckPart::check("views", views, keys, None),
      GameStateCheckPart::check("attacks", attacks, keys, None),
      GameStateCheckPart::check("staggers", staggers, keys, None),
      GameStateCheckPart::check("memories", memories, keys, None),
      GameStateCheckPart::check("scripts", scripts, keys, None),
      GameStateCheckPart::check("last_steps", last_steps, keys, None),
      GameStateCheckPart::check("navigation", navigation, keys, None),
      GameStateCheckPart::check("alife", alife, keys, None),
      GameStateCheckPart::check("animation", animation, keys, None),
      GameStateCheckPart::check("bodies", bodies, keys, Some(&mut resources)),
      GameStateCheckPart::check("volumes", volumes, keys, None),
      GameStateCheckPart::check("corpses", corpses, keys, None),
      GameStateCheckPart::check("factions", factions, keys, None),
      GameStateCheckPart::check("progress", progress, keys, None),
      GameStateCheckPart::check("rules", rules, keys, None),
      GameStateCheckPart::check("level", level, keys, None),
    ]
  }

  fn read_millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
  }
}

impl GameRead for GameStateCheckRead {
  type Report = GameStateCheckReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStateCheckReport {
    let state: &GameState = stepper.get_state();
    let started: Instant = Instant::now();
    let saved: GameSaved = state.take_saved();
    let clone: Duration = started.elapsed();
    let keys: StateKeys<'_> = state.static_data.get_state_keys();

    GameStateCheckReport {
      tick: stepper.get_time().tick,
      objects: state.world.objects.get_records().len(),
      clone,
      parts: Self::check_parts(&saved, &keys),
    }
  }

  fn describe(report: GameStateCheckReport) -> ConsoleAnswer {
    let mut lines: Vec<String> = vec![format!(
      "Tick {}, {} objects: a save's snapshot copies in {:.3} ms",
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
        (None, true, false) => String::from("reads back the same save but digests apart"),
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

    ConsoleAnswer {
      lines,
      is_failed,
      value: None,
    }
  }
}
