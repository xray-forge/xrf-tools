use xrf_game_console::ConsoleAnswer;
use xrf_game_contract::Hit;
use xrf_game_health::CreatureHarm;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_math::glam::Vec3;

use crate::read::damage::game_damage_row::GameDamageRow;
use crate::read::damage::game_damage_table_report::GameDamageTableReport;
use crate::read::damage::game_harm_reading::GameHarmReading;
use crate::read::damage::game_hit_place::GameHitPlace;
use crate::read::game_read::GameRead;

/// Read of the damage table: one hit of each damage type, weighed on a creature as the game weighs those that land.
#[derive(Clone, Debug, PartialEq)]
pub struct GameDamageTableRead {
  /// Raw id of the creature; the player when `None`.
  pub creature: Option<u64>,
  /// Bone the hit lands on; `None` for none.
  pub bone: Option<String>,
  /// Power of the hit; [`Self::POWER`] when `None`.
  pub power: Option<f32>,
  /// Piercing of the hit against armour; 0 when `None`.
  pub armor_piercing: Option<f32>,
}

impl GameDamageTableRead {
  /// Power of the hit when none is given.
  pub const POWER: f32 = 1.0;

  /// Answer for an id that no object has.
  const NO_OBJECT: &'static str = "No such creature: give the id of one, as find and the inspector write it";

  /// Weighs the hits on the creature, or returns the reason it takes none.
  fn weigh(self, state: &GameState) -> Result<GameDamageTableReport, String> {
    let objects: &ObjectRegistry = &state.world.objects;
    let target: ObjectId = self
      .creature
      .map_or(Some(state.world.player), ObjectId::of_raw)
      .ok_or_else(|| String::from(Self::NO_OBJECT))?;
    let entity: &EntityName = objects
      .get_entity(target)
      .ok_or_else(|| String::from(Self::NO_OBJECT))?;
    // An object without a damage model, such as an item or a crow, has its hits dropped.
    let health: f32 = objects
      .get_creatures()
      .get(target)
      .filter(|_| state.get_damage_model(target).is_some())
      .ok_or_else(|| format!("{entity} {target} takes no hits"))?
      .health;

    if let Some(bone) = &self.bone {
      let Some(body) = state.world.stores.bodies.get(target) else {
        return Err(format!(
          "{entity} {target} has no body now, so its bones are unknown: leave the bone out"
        ));
      };

      if !(0..)
        .map_while(|index| body.model.get_bone_name(index))
        .any(|name| name.eq_ignore_ascii_case(bone))
      {
        return Err(format!("The body of {entity} {target} has no bone '{bone}'"));
      }
    }

    let power: f32 = self.power.unwrap_or(Self::POWER);
    let armor_piercing: f32 = self.armor_piercing.unwrap_or_default();
    let rows: Vec<GameDamageRow> = state
      .static_data
      .health
      .get_rules()
      .iter()
      .filter_map(|rule| {
        let harm: CreatureHarm = state.preview_hit(&Hit {
          target,
          owner: target,
          weapon: None,
          bone: self.bone.clone(),
          damage_type: rule.id,
          power,
          armor_piercing,
          direction: Vec3::ZERO,
          impulse: 0.0,
        })?;

        Some(GameDamageRow {
          damage_type: rule.name.clone(),
          derives_from: rule.derives_from.clone(),
          harm: GameHarmReading::of(&harm, harm.wound, &state.static_data.attributes),
          hits_to_kill: GameDamageRow::count_hits(health, harm.lost),
        })
      })
      .collect();

    Ok(GameDamageTableReport {
      object_id: target.get_raw(),
      entity: entity.to_string(),
      health,
      zones: GameHitPlace::list_zones(self.bone.as_deref(), &state.static_data.body_zones),
      bone: self.bone,
      power,
      armor_piercing,
      rows,
    })
  }
}

impl GameRead for GameDamageTableRead {
  type Report = Result<GameDamageTableReport, String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    self.weigh(stepper.get_state())
  }

  fn describe(report: Self::Report) -> ConsoleAnswer {
    match report {
      Ok(report) => ConsoleAnswer::succeed(report.describe()),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }
}
