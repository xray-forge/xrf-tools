use xrf_collections::BTreeSet;
use xrf_game_behaviour::Stagger;
use xrf_game_collision::CreatureShape;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{LoopStepper, LoopTime};
use xrf_game_movement::{Knockdown, KnockdownStage, Knockdowns, Mover};
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_game_state::{GameState, GameStores};
use xrf_math::glam::Vec3;
use xrf_physics::RigidBodyState;

use crate::read::alife::game_alife_near::GameAlifeNear;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::falls::game_creature_fall::GameCreatureFall;
use crate::read::falls::game_creature_fall_state::GameCreatureFallState;
use crate::read::falls::game_creature_falls_report::GameCreatureFallsReport;
use crate::read::game_read::GameRead;

/// Creature falls read: every online creature off its feet or worn down by hits counted by what it does, and up to
/// `rows` of them nearest the player. It walks the two stores once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameCreatureFallsRead {
  pub rows: usize,
}

impl GameCreatureFallsRead {
  /// The panel's read.
  pub const PANEL: Self = Self {
    rows: GameAlifeRead::PANEL.rows,
  };

  /// The drawing's read, whose bodies are looked at from afar.
  pub const DRAWN: Self = Self {
    rows: GameAlifeRead::MOST_ROWS as usize,
  };

  /// Finds what creature `id` does at `time`; `None` for one on its feet that no hit wore down.
  fn find_state(state: &GameState, id: ObjectId, time: &LoopTime) -> Option<GameCreatureFallState> {
    let GameStores {
      knockdowns, staggers, ..
    } = &state.world.stores;

    match knockdowns.get(id).map(Knockdown::get_stage) {
      Some(KnockdownStage::Falling(_)) => Some(GameCreatureFallState::Falling),
      Some(KnockdownStage::Lying { .. }) if !state.world.objects.is_alive(id) => Some(GameCreatureFallState::Dead),
      Some(KnockdownStage::Lying { since }) if Knockdowns::is_pinned(*since, time) => {
        Some(GameCreatureFallState::Pinned)
      }
      Some(KnockdownStage::Lying { .. }) => Some(GameCreatureFallState::Lying),
      Some(KnockdownStage::Rising(_)) => Some(GameCreatureFallState::Rising),
      None => {
        let stagger: &Stagger = staggers.get(id).filter(|_| state.world.objects.is_alive(id))?;

        if stagger.find_motion(time.tick).is_some() {
          return Some(GameCreatureFallState::Staggering);
        }

        Self::find_worn(state, id, time)
          .filter(|worn| *worn > 0.0)
          .map(|_| GameCreatureFallState::Worn)
      }
    }
  }

  /// Power of the hits that wear creature `id` down at `time`; `None` for one none wore down, or hits never stagger.
  fn find_worn(state: &GameState, id: ObjectId, time: &LoopTime) -> Option<f32> {
    let section: &str = &state.world.objects.get_records().get(id)?.section;

    let recovery: f32 = state.static_data.staggers.get(section)?.recovery;

    Some(state.world.stores.staggers.get(id)?.find_worn(time, recovery))
  }

  /// Seconds from tick `since` to `time`.
  fn count_seconds(time: &LoopTime, since: u64) -> f32 {
    time.tick.saturating_sub(since) as f32 * time.step.as_secs_f32()
  }

  /// Reads the fall of the creature `near` names at `time`.
  fn read_fall(state: &GameState, near: GameAlifeNear, time: &LoopTime) -> Option<GameCreatureFall> {
    let GameAlifeNear { id, squared } = near;
    let record: &ObjectRecord = state.world.objects.get_records().get(id)?;
    let stores: &GameStores = &state.world.stores;
    let down: Option<&Knockdown> = stores.knockdowns.get(id);
    let stagger: Option<&Stagger> = stores.staggers.get(id);
    let shape: Option<&CreatureShape> = state.static_data.creature_shapes.find(&record.section);
    let mut fall: GameCreatureFall = GameCreatureFall {
      id,
      name: record.name.clone(),
      distance_m: squared.sqrt(),
      state: Self::find_state(state, id, time)?,
      speed_m_per_s: stores
        .movers
        .get(id)
        .map_or(0.0, |mover: &Mover| mover.get_velocity().length()),
      calm_s: None,
      since_s: None,
      motion: stagger
        .and_then(|stagger| stagger.find_motion(time.tick))
        .map(|motion| motion.to_string()),
      worn: Self::find_worn(state, id, time),
      stagger_threshold: state
        .static_data
        .staggers
        .get(&record.section)
        .map(|definition| definition.threshold),
      knockdown_speed_m_per_s: shape.map(|shape| shape.knockdown_speed),
      position_m: record.position.to_array(),
      joints: Self::list_joints(state, id, down),
    };

    match down.map(Knockdown::get_stage) {
      Some(KnockdownStage::Falling(falling)) => fall.calm_s = Some(falling.calm),
      Some(KnockdownStage::Lying { since }) => fall.since_s = Some(Self::count_seconds(time, *since)),
      Some(KnockdownStage::Rising(rise)) => {
        fall.since_s = Some(Self::count_seconds(time, rise.since));
        fall.motion = rise.motion.as_ref().map(ToString::to_string);
      }
      None => {}
    }

    Some(fall)
  }

  /// The joints of the ragdoll creature `id` lies `down` as.
  fn list_joints(state: &GameState, id: ObjectId, down: Option<&Knockdown>) -> Vec<[Vec3; 2]> {
    let Some((ragdoll, down)) = state
      .world
      .stores
      .bodies
      .get(id)
      .and_then(|body| body.model.get_ragdoll().ok())
      .zip(down)
    else {
      return Vec::new();
    };
    let parts: Vec<RigidBodyState> = down.list_parts();

    parts
      .iter()
      .enumerate()
      .filter_map(|(index, part)| {
        let parent: &RigidBodyState = parts.get(ragdoll.get_shape().get_parent(index)?)?;

        Some([parent.position, part.position])
      })
      .collect()
  }
}

impl GameRead for GameCreatureFallsRead {
  type Report = GameCreatureFallsReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameCreatureFallsReport {
    let state: &GameState = stepper.get_state();
    let time: &LoopTime = stepper.get_time();
    let GameStores {
      knockdowns, staggers, ..
    } = &state.world.stores;
    // Without a record of the player nothing is nearer than anything, so ids order the list.
    let from: Option<Vec3> = state
      .world
      .objects
      .get_records()
      .get(state.world.player)
      .map(|record| record.position);
    let ids: BTreeSet<ObjectId> = knockdowns
      .iter()
      .map(|(id, _)| id)
      .chain(staggers.iter().map(|(id, _)| id))
      .filter(|id| state.world.objects.is_online(*id))
      .collect();
    let mut report: GameCreatureFallsReport = GameCreatureFallsReport {
      falling_parts: Knockdowns::count_falling(knockdowns, &state.world.objects),
      most_falling_parts: Knockdowns::PART_BUDGET,
      ..GameCreatureFallsReport::default()
    };
    let mut weighed: Vec<GameAlifeNear> = Vec::new();

    for id in ids {
      let (Some(record), Some(fall)) = (
        state.world.objects.get_records().get(id),
        Self::find_state(state, id, time),
      ) else {
        continue;
      };

      report.count(fall);
      weighed.push(GameAlifeNear {
        id,
        squared: from.map_or(0.0, |from| record.position.distance_squared(from)),
      });
    }

    report.nearest = GameAlifeNear::keep_nearest(weighed, self.rows)
      .into_iter()
      .filter_map(|near| Self::read_fall(state, near, time))
      .collect();
    report
  }

  fn describe(report: GameCreatureFallsReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
