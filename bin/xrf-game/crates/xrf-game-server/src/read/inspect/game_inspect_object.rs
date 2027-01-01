use std::fmt::Display;

use serde::{Serialize, Serializer};
use xrf_game_objects::{EntityName, ObjectId, ObjectScheduleKind, ObjectSwitching};

use crate::read::game_id_number::GameIdNumber;
use crate::read::inspect::game_inspect_attribute::GameInspectAttribute;
use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_effect::GameInspectEffect;
use crate::read::inspect::game_inspect_inventory::GameInspectInventory;
use crate::read::inspect::game_inspect_motion::GameInspectMotion;
use crate::read::inspect::game_inspect_projectile::GameInspectProjectile;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_rigid_body::GameInspectRigidBody;
use crate::read::inspect::game_inspect_stimulus::GameInspectStimulus;
use crate::read::inspect::game_inspect_worn_item::GameInspectWornItem;
use crate::read::relations::game_object_relation_report::GameObjectRelationReport;
use crate::read::relations::game_object_relation_subject::GameObjectRelationSubject;
use crate::read::relations::game_relation_reading::GameRelationReading;
use crate::read::weapon::game_attack_reading::GameAttackReading;

/// Object copied by the inspect read: the inspector and the console show its lines, and agents read its values.
/// Positions are in engine space.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInspectObject {
  /// Id, as `inspect` takes it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  /// Registry slot.
  pub(crate) slot: u32,
  /// Slot generation.
  pub(crate) generation: u32,
  /// Name.
  pub(crate) name: String,
  /// Entity it is an object of.
  pub(crate) entity: EntityName,
  /// Placement key, as `inspect` takes it too; null for an object created during play.
  pub(crate) placement: Option<String>,
  /// Story id; null when none.
  pub(crate) story_id: Option<String>,
  /// Online switching: `byDistance`, `alwaysOnline`, `alwaysOffline` or `group`.
  #[serde(serialize_with = "GameInspectObject::serialize_switching")]
  pub(crate) switching: ObjectSwitching,
  /// Tick the object came online at; null while offline.
  pub(crate) online_since_tick: Option<u64>,
  /// Position in metres.
  pub position_m: [f32; 3],
  /// Spawn angles in degrees.
  pub(crate) angles_deg: [f32; 3],
  /// Name of its level; null off the graph.
  pub(crate) level: Option<String>,
  /// World graph vertex; null when none.
  pub(crate) game_vertex: Option<usize>,
  /// Parent; null when none.
  pub(crate) parent: Option<GameInspectRelative>,
  /// Children.
  pub(crate) children: GameInspectRelatives,
  /// Squad; null when none.
  pub(crate) squad: Option<GameInspectRelative>,
  /// Squad members; null when the object is no squad.
  pub(crate) members: Option<GameInspectRelatives>,
  /// Assigned smart terrain; null when none.
  pub(crate) smart: Option<GameInspectRelative>,
  /// Volumes, such as quest zones and smart terrains, that a creature is inside of.
  pub(crate) volumes: GameInspectRelatives,
  /// Creatures inside the object's own volume.
  pub(crate) occupants: GameInspectRelatives,
  /// Faction of a person or a squad; null for any other.
  pub(crate) faction: Option<String>,
  /// Species of a creature; null for any other.
  pub(crate) species: Option<String>,
  /// Its regard for the player, as `relation` gives it; null for the player and where nothing tells.
  pub(crate) to_player: Option<GameRelationReading>,
  /// Regard of the player for it.
  pub(crate) from_player: Option<GameRelationReading>,
  /// Schedule row kind: `creature`, `smartTerrain` or `group`; null when A-Life never updates the object offline.
  #[serde(serialize_with = "GameInspectObject::serialize_schedule_kind")]
  pub(crate) schedule_kind: Option<ObjectScheduleKind>,
  /// Whether a script controls the object directly; null without a schedule row.
  pub(crate) is_directly_controlled: Option<bool>,
  /// Tick of the last offline update; null before the first or without a schedule row.
  pub(crate) schedule_updated_tick: Option<u64>,
  /// Creature health from its record; null for a non-creature.
  pub(crate) health: Option<f32>,
  /// Damage model of a creature; null for an object without one.
  pub(crate) damage_model: Option<GameInspectDamageModel>,
  /// Effects on a creature, in the order first put on; null for an object that is no creature online.
  pub(crate) effects: Option<Vec<GameInspectEffect>>,
  /// Attributes of a creature: each stored one, and each other one an effect or a worn item modifies; null for an
  /// object that is no creature online.
  pub(crate) attributes: Option<Vec<GameInspectAttribute>>,
  /// Items a creature wears, with what each changes; null for an object that is no creature.
  pub(crate) worn: Option<Vec<GameInspectWornItem>>,
  /// Memory of a creature, newest first; null for an object without one.
  pub(crate) memory: Option<Vec<GameInspectStimulus>>,
  /// Cycle of a walking creature; null for an object that does not walk.
  pub(crate) motion: Option<GameInspectMotion>,
  /// Trader profile; null for a non-trader.
  pub(crate) profile: Option<String>,
  /// Trader character; null when none.
  pub(crate) character: Option<String>,
  /// Trader rank; null when none.
  pub(crate) rank: Option<i32>,
  /// Trader reputation; null when none.
  pub(crate) reputation: Option<i32>,
  /// Whether a living trader reloads without ammo in its inventory; null for a non-trader.
  pub(crate) is_infinite_ammo: Option<bool>,
  /// Ammunition rounds; null for non-ammunition.
  pub(crate) rounds: Option<u16>,
  /// Rounds in a firearm's magazine; null for other objects.
  pub(crate) magazine_rounds: Option<u16>,
  /// Loaded ammo type, an index into the firearm's `ammo_class`; null for other objects.
  pub(crate) ammo_type: Option<u8>,
  /// Rounds for the second attack built into a firearm; null for other objects, and until it was first loaded.
  pub(crate) secondary_magazine_rounds: Option<u16>,
  /// Loaded ammo type of that second attack, an index into the firearm's `ammo_class`; null as its rounds are.
  pub(crate) secondary_ammo_type: Option<u8>,
  /// Ways a weapon attacks, its own first, with each value of the next shot or strike and its `sources`; null for
  /// other objects.
  pub(crate) attacks: Option<Vec<GameAttackReading>>,
  /// Flight of a projectile; null for an object that flies nowhere.
  pub(crate) projectile: Option<GameInspectProjectile>,
  /// Fall of a loose item; null for an object at rest or held.
  pub(crate) rigid_body: Option<GameInspectRigidBody>,
  /// Place in the holder's inventory: the name of its slot, or `pack`; null when no owner holds it.
  pub(crate) item_place: Option<String>,
  /// Inventory of the object; null when it keeps none.
  pub(crate) inventory: Option<GameInspectInventory>,
}

impl GameInspectObject {
  /// Describes the object on one line: id, name and entity.
  pub(crate) fn describe_summary(&self) -> String {
    format!("{} {}: {}", self.id, self.name, self.entity)
  }

  /// Describes the identity: summary, id slot and generation, placement and story id, switching and online state.
  pub fn describe_object(&self) -> Vec<String> {
    let placement: &str = self.placement.as_deref().unwrap_or("none, made during play");
    let switching: &str = match self.switching {
      ObjectSwitching::ByDistance => "by distance from the player",
      ObjectSwitching::AlwaysOnline => "never: always online",
      ObjectSwitching::AlwaysOffline => "never: always offline",
      ObjectSwitching::Group => "with its members, as a squad",
    };

    vec![
      self.describe_summary(),
      format!("slot {}, generation {}", self.slot, self.generation),
      format!(
        "placement {placement}, story id {}",
        Self::describe_option(self.story_id.as_ref())
      ),
      format!("switches {switching}"),
      self
        .online_since_tick
        .map_or_else(|| String::from("offline"), |tick| format!("online since tick {tick}")),
    ]
  }

  /// Describes the place: position and angles in engine axes, level and graph vertices.
  pub fn describe_place(&self) -> Vec<String> {
    let [x, y, z]: [f32; 3] = self.position_m;
    let [pitch, yaw, roll]: [f32; 3] = self.angles_deg;

    vec![
      format!("at x {x:.2} y {y:.2} z {z:.2}"),
      format!("angles x {pitch:.1}° y {yaw:.1}° z {roll:.1}°"),
      format!(
        "level {}, game vertex {}",
        Self::describe_option(self.level.as_ref()),
        Self::describe_option(self.game_vertex)
      ),
    ]
  }

  /// Describes the relations: parent, children, squad or members, assigned smart terrain, who is inside what, and who
  /// it and the player are to each other.
  pub fn describe_relations(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![match (&self.parent, &self.item_place) {
      (None, _) => String::from("held by nothing"),
      (Some(parent), None) => format!("held by {}", parent.describe()),
      (Some(parent), Some(place)) => format!("held by {}, in its {place}", parent.describe()),
    }];

    if self.children.count == 0 {
      lines.push(String::from("holds nothing"));
    } else {
      lines.extend(self.children.describe("holds"));
    }

    if let Some(squad) = &self.squad {
      lines.push(format!("member of squad {}", squad.describe()));
    }

    if let Some(members) = &self.members {
      lines.extend(members.describe("members"));
    }

    if self.squad.is_some() || self.members.is_some() {
      lines.push(self.smart.as_ref().map_or_else(
        || String::from("assigned to no smart terrain"),
        |smart| format!("assigned to smart terrain {}", smart.describe()),
      ));
    }

    for (title, list) in [("inside volumes", &self.volumes), ("creatures inside", &self.occupants)] {
      if list.count > 0 {
        lines.extend(list.describe(title));
      }
    }

    if self.faction.is_some() || self.species.is_some() {
      lines.push(GameObjectRelationSubject::describe_kinds(
        self.faction.as_deref(),
        self.species.as_deref(),
      ));
    }

    for (title, reading) in [
      ("regards the player", &self.to_player),
      ("the player regards it", &self.from_player),
    ] {
      if reading.is_some() {
        lines.push(format!(
          "{title}: {}",
          GameObjectRelationReport::describe_regard(reading.as_ref())
        ));
      }
    }

    lines
  }

  /// Describes the schedule: the kind of offline update, the controller and the last update's tick.
  pub fn describe_schedule(&self) -> Vec<String> {
    let Some(kind) = self.schedule_kind else {
      return vec![String::from("A-Life never updates it offline: it has no schedule row")];
    };
    let kind: &str = match kind {
      ObjectScheduleKind::Creature => "a creature",
      ObjectScheduleKind::SmartTerrain => "a smart terrain",
      ObjectScheduleKind::Group => "a squad",
    };
    let control: &str = if self.is_directly_controlled == Some(true) {
      "under A-Life's direct control"
    } else {
      "steered by a script"
    };

    vec![
      format!("{kind}, {control}"),
      self.schedule_updated_tick.map_or_else(
        || String::from("not updated offline yet"),
        |tick| format!("last updated offline at tick {tick}"),
      ),
    ]
  }

  /// Describes a creature's health, a trader's profile, an ammo box's rounds or a firearm's magazine.
  pub fn describe_concerns(&self) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    if let Some(health) = self.health {
      lines.push(format!("health {health:.2}"));
    }

    if let Some(motion) = &self.motion {
      lines.push(motion.describe());
    }

    if let Some(profile) = &self.profile {
      lines.push(format!(
        "profile {profile}, character {}",
        Self::describe_option(self.character.as_deref())
      ));
      lines.push(format!(
        "rank {}, reputation {}",
        Self::describe_option(self.rank),
        Self::describe_option(self.reputation)
      ));

      if self.is_infinite_ammo == Some(true) {
        lines.push(String::from("infinite ammo: reloads from nothing while alive"));
      }
    }

    if let Some(rounds) = self.rounds {
      lines.push(format!("{rounds} rounds left"));
    }

    if let (Some(rounds), Some(ammo_type)) = (self.magazine_rounds, self.ammo_type) {
      lines.push(format!("{rounds} rounds loaded of ammo type {ammo_type}"));
    }

    if let (Some(rounds), Some(ammo_type)) = (self.secondary_magazine_rounds, self.secondary_ammo_type) {
      lines.push(format!(
        "{rounds} rounds loaded for its second attack, of ammo type {ammo_type}"
      ));
    }

    if let Some(inventory) = &self.inventory {
      lines.push(inventory.describe());
    }

    if lines.is_empty() {
      lines.push(String::from("No concern table holds it"));
    }

    lines
  }

  /// Describes the damage model of a creature, or that its hits are dropped; empty for other objects.
  pub fn describe_health(&self) -> Vec<String> {
    match (self.health, &self.damage_model) {
      (None, _) => Vec::new(),
      (Some(_), None) => vec![String::from("no creature: hits dropped")],
      (Some(_), Some(model)) => model.describe(),
    }
  }

  /// Describes the ways a weapon attacks, with every value of each and what makes it so; empty for other objects.
  pub fn describe_attacks(&self) -> Vec<String> {
    self
      .attacks
      .iter()
      .flatten()
      .flat_map(GameAttackReading::describe)
      .collect()
  }

  /// Describes the flight of a projectile; empty for other objects.
  pub fn describe_projectile(&self) -> Vec<String> {
    self
      .projectile
      .as_ref()
      .map_or_else(Vec::new, GameInspectProjectile::describe)
  }

  /// Describes the fall of a loose item; empty for other objects.
  pub fn describe_rigid_body(&self) -> Vec<String> {
    self
      .rigid_body
      .as_ref()
      .map_or_else(Vec::new, GameInspectRigidBody::describe)
  }

  /// Describes the effects on a creature, in the order first put on; empty when there are none.
  pub fn describe_effects(&self) -> Vec<String> {
    self
      .effects
      .iter()
      .flatten()
      .flat_map(GameInspectEffect::describe)
      .collect()
  }

  /// Describes the items a creature wears with what each changes; empty when it wears none.
  pub fn describe_worn(&self) -> Vec<String> {
    self
      .worn
      .iter()
      .flatten()
      .flat_map(GameInspectWornItem::describe)
      .collect()
  }

  /// Describes each attribute of a creature on one line; empty for an object that is no creature online.
  pub fn describe_attributes(&self) -> Vec<String> {
    self
      .attributes
      .iter()
      .flatten()
      .map(GameInspectAttribute::describe)
      .collect()
  }

  /// Describes the memory in two lines per stimulus, newest first; empty for an object without one.
  pub fn describe_memory(&self) -> Vec<String> {
    self
      .memory
      .iter()
      .flatten()
      .flat_map(GameInspectStimulus::describe)
      .collect()
  }

  /// Formats `value`, or `none`.
  fn describe_option(value: Option<impl Display>) -> String {
    value.map_or_else(|| String::from("none"), |value| value.to_string())
  }

  /// Writes the name of `switching`.
  ///
  /// # Errors
  ///
  /// Returns the error of `serializer`.
  fn serialize_switching<S: Serializer>(switching: &ObjectSwitching, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(match switching {
      ObjectSwitching::ByDistance => "byDistance",
      ObjectSwitching::AlwaysOnline => "alwaysOnline",
      ObjectSwitching::AlwaysOffline => "alwaysOffline",
      ObjectSwitching::Group => "group",
    })
  }

  /// Writes the name of the schedule row `kind`, or null without one.
  ///
  /// # Errors
  ///
  /// Returns the error of `serializer`.
  #[expect(clippy::ref_option, reason = "serde lends the field as it is")]
  fn serialize_schedule_kind<S: Serializer>(
    kind: &Option<ObjectScheduleKind>,
    serializer: S,
  ) -> Result<S::Ok, S::Error> {
    kind
      .map(|kind| match kind {
        ObjectScheduleKind::Creature => "creature",
        ObjectScheduleKind::SmartTerrain => "smartTerrain",
        ObjectScheduleKind::Group => "group",
      })
      .serialize(serializer)
  }
}
