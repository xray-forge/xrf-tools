use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeMap;
use xrf_game_expression::{ExpressionContext, ExpressionRoles};
use xrf_game_facts::FactValues;
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_objects::{
  ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSchedule, ObjectScheduleKind, TeleportCause,
};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::character::simulation_characters::SimulationCharacters;
use crate::config::simulation_config::SimulationConfig;
use crate::squad::squad_description::SquadDescription;
use crate::start::ring_formation::RingFormation;
use crate::start::simulation_place::SimulationPlace;
use crate::start::simulation_start_report::SimulationStartReport;

/// Creates the start squads of a new game (`sim_board:fill_start_position`), in config order.
///
/// Each is assigned to its smart terrain, with its drawn members at its spawn point. Ids follow X-Ray: a squad, its
/// members, then the next squad. Draws use the game seed and the squad's id, so a seed always gives the same start. A
/// missing spawn patrol places the squad at its smart terrain with an issue, where vanilla aborts.
pub struct SimulationStart<'a> {
  pub config: &'a SimulationConfig,
  pub graph: &'a WorldGraph,
  pub patrols: &'a GamePatrols,
  /// Values of the facts that the conditions of `config` read.
  pub facts: FactValues<'a>,
  pub characters: &'a SimulationCharacters<'a>,
  pub seed: u64,
}

impl SimulationStart<'_> {
  /// Random domain of the spawn point; the next one is of the random members.
  const SPAWN_POINT_DOMAIN: u64 = RandomAddress::domain("simulation.squad.spawn_point");
  const MEMBERS_DOMAIN: u64 = RandomAddress::domain("simulation.squad.members");

  /// Spawn point that means the smart terrain itself.
  const SPAWN_POINT_SELF: &'static str = "self";

  /// Creates every start squad in `objects` and returns a report.
  ///
  /// `made` runs on each new member before the next object takes an id, as `create_npc`'s `alife():create` calls
  /// `spawn_supplies`. The issues it returns are added to the report.
  pub fn create(
    &self,
    objects: &mut ObjectRegistry,
    made: &mut dyn FnMut(&mut ObjectRegistry, ObjectId) -> Vec<String>,
  ) -> SimulationStartReport {
    let smarts: BTreeMap<String, ObjectId> = objects
      .get_records()
      .iter()
      .filter(|(_, record)| AlifeClass::from_cls_id(&record.class) == AlifeClass::SeSmartTerrain)
      .map(|(id, record)| (record.name.clone(), id))
      .collect();
    let mut report: SimulationStartReport = SimulationStartReport::default();

    for start in self.config.get_start() {
      let Some(smart) = smarts.get(&start.smart).copied() else {
        report.issues.push(format!(
          "Start squad [{}] names smart terrain '{}', which the spawn lacks",
          start.squad, start.smart
        ));
        continue;
      };

      if let Err(issue) = self.create_squad(objects, &start.squad, smart, made, &mut report) {
        report
          .issues
          .push(format!("Start squad [{}] at '{}' {issue}", start.squad, start.smart));
      }
    }

    report
  }

  /// Creates squad `section` at `smart` with its members (`sim_board:create_squad`), running `made` on each.
  fn create_squad(
    &self,
    objects: &mut ObjectRegistry,
    section: &str,
    smart: ObjectId,
    made: &mut dyn FnMut(&mut ObjectRegistry, ObjectId) -> Vec<String>,
    report: &mut SimulationStartReport,
  ) -> Result<(), String> {
    let squad: &SquadDescription = self
      .config
      .get_squad(section)
      .ok_or_else(|| String::from("has no squad section that reads"))?;
    let class: &ClsId = self
      .config
      .get_class(section)
      .ok_or_else(|| String::from("has no class"))?;
    let smart_place: SimulationPlace =
      Self::find_place(objects, smart).ok_or_else(|| String::from("stands at a smart terrain with no game vertex"))?;
    let id: ObjectId = self
      .create_object(objects, section, class, smart_place)
      .ok_or_else(|| String::from("found no free id"))?;
    // A squad exists and is assigned to its smart terrain from its creation, even without members.
    objects.form_group(id, Some(smart));

    let place: SimulationPlace = match self.pick_spawn_point(squad, id) {
      Some(name) if name != Self::SPAWN_POINT_SELF => match self.find_patrol_point(name) {
        Some(place) => place,
        None => {
          report.issues.push(format!(
            "Squad [{section}] spawns at patrol '{name}', which the spawn lacks; it spawns at its smart terrain"
          ));
          smart_place
        }
      },
      _ => smart_place,
    };

    let members: Vec<&str> = self.draw_members(squad, id);
    let ring: RingFormation = RingFormation { count: members.len() };

    for (index, member) in members.into_iter().enumerate() {
      let (Some(member_class), Some(creature)) = (self.config.get_class(member), self.config.get_creature(member))
      else {
        continue;
      };
      let member_place: SimulationPlace = SimulationPlace {
        position: place.position + ring.get_offset(index),
        ..place
      };
      let Some(member_id) = self.create_object(objects, member, member_class, member_place) else {
        report
          .issues
          .push(format!("Squad [{section}]'s member [{member}] found no free id"));
        continue;
      };

      let mut issues: Vec<String> = creature
        .make(objects, member_id, self.characters)
        .err()
        .into_iter()
        .collect();

      issues.extend(made(objects, member_id));
      report.issues.extend(
        issues
          .into_iter()
          .map(|issue| format!("Squad [{section}]'s member [{member}]: {issue}")),
      );

      objects.join_group(id, member_id);
      report.members += 1;
    }

    if objects.get_group_members(id).is_empty() {
      report.issues.push(format!("Squad [{section}] created no member"));
    } else {
      // The squad is moved to the point its members ring, keeping its direction. X-Ray's `register_member` puts it on
      // its first member, where every member is created on that one point.
      let direction: Vec3 = objects
        .get_records()
        .get(id)
        .map_or(Vec3::ZERO, |record| record.direction);

      objects.teleport_to(id, self.place_of(place, direction), TeleportCause::Spawn);
    }

    report.squads += 1;

    Ok(())
  }

  /// Creates an object of `section` and `class` at `place`, scheduled by its class as X-Ray does.
  fn create_object(
    &self,
    objects: &mut ObjectRegistry,
    section: &str,
    class: &ClsId,
    place: SimulationPlace,
  ) -> Option<ObjectId> {
    let id: ObjectId = objects.create_in_play(section, class, self.place_of(place, Vec3::ZERO))?;

    if let Some(kind) = ObjectScheduleKind::of_class(AlifeClass::from_cls_id(class)) {
      objects.set_schedule(
        id,
        ObjectSchedule {
          kind,
          direct_control: true,
          updated: None,
        },
      );
    }

    Some(id)
  }

  /// Chooses the spawn point of squad `id` (`create_npc`'s `spawn_point`).
  fn pick_spawn_point<'a>(&self, squad: &'a SquadDescription, id: ObjectId) -> Option<&'a str> {
    squad
      .spawn_point
      .pick(&ExpressionContext {
        values: &self.facts,
        roles: ExpressionRoles::default(),
        seed: self.seed,
        address: Self::address(Self::SPAWN_POINT_DOMAIN, id),
      })?
      .as_deref()
  }

  /// Draws the members of squad `id`: each fixed member once, then `npc_in_squad` random ones, with repeated names more
  /// likely (`create_npc`'s `math.random`).
  fn draw_members<'a>(&self, squad: &'a SquadDescription, id: ObjectId) -> Vec<&'a str> {
    let mut members: Vec<&str> = squad.members.iter().map(String::as_str).collect();

    if squad.random_members.is_empty() {
      return members;
    }

    let mut random: RandomStream = RandomStream::new(self.seed, Self::address(Self::MEMBERS_DOMAIN, id));
    let count: u64 = u64::from(squad.size.min) + random.below(u64::from(squad.size.max - squad.size.min) + 1);

    for _ in 0..count {
      let index: u64 = random.below(squad.random_members.len() as u64);

      members.push(&squad.random_members[usize::try_from(index).unwrap_or_default()]);
    }

    members
  }

  /// Returns the place of object `id`, or `None` without a game vertex.
  fn find_place(objects: &ObjectRegistry, id: ObjectId) -> Option<SimulationPlace> {
    let record: &ObjectRecord = objects.get_records().get(id)?;

    Some(SimulationPlace {
      position: record.position,
      level_vertex: record.level_vertex,
      game_vertex: Some(record.game_vertex?),
    })
  }

  /// Returns the first point of patrol `name` (`patrol(name):point(0)`).
  fn find_patrol_point(&self, name: &str) -> Option<SimulationPlace> {
    let point = self.patrols.get(name)?.get_points().first()?;

    Some(SimulationPlace {
      position: point.position,
      level_vertex: point.level_vertex,
      game_vertex: point.game_vertex,
    })
  }

  /// Returns the graph level of `place`, from its game vertex.
  fn find_level(&self, place: SimulationPlace) -> Option<u8> {
    self.graph.get_vertex(place.game_vertex?).map(|vertex| vertex.level)
  }

  /// Converts `place` to a registry place facing `direction`.
  fn place_of(&self, place: SimulationPlace, direction: Vec3) -> ObjectPlace {
    ObjectPlace {
      position: place.position,
      direction,
      level: self.find_level(place),
      game_vertex: place.game_vertex,
      level_vertex: place.level_vertex,
    }
  }

  /// Returns the draw address of squad `id` in `domain` at the first step of a new game.
  fn address(domain: u64, id: ObjectId) -> RandomAddress {
    RandomAddress {
      domain,
      entity: id.get_raw(),
      step: 0,
      ordinal: 0,
    }
  }
}
