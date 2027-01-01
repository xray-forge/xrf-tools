use std::sync::LazyLock;

use serde::Serialize;
use xrf_game_definition::{
  DefinitionChoice, DefinitionFieldSchema, DefinitionItem, DefinitionPart, DefinitionReader, DefinitionSchema,
  DefinitionShape, DefinitionVariant, DefinitionVariants,
};

use crate::knockback::body_build::BodyBuild;
use crate::knockback::push::blast_push::BlastPush;
use crate::knockback::push::blow_push::BlowPush;
use crate::knockback::push::push_rule::PushRule;
use crate::knockback::push::shot_push::ShotPush;

/// Push that a damage type gives the body it hits: a rule, with the rule's own speeds beside it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum HitPush {
  Blast(BlastPush),
  Blow(BlowPush),
  Shot(ShotPush),
  None,
}

impl HitPush {
  /// Returns the least speed in m/s at which it knocks down a body of `build`, or `None` for one it never does.
  pub(crate) fn find_knockdown_speed(&self, build: &BodyBuild, is_player: bool) -> Option<f32> {
    match self {
      Self::Blast(_) => Some(build.knockdown_speed),
      Self::Blow(blow) => Some(blow.knockdown),
      Self::Shot(shot) => (!is_player).then_some(shot.knockdown),
      Self::None => None,
    }
  }

  /// Returns the least speed in m/s at which it shoves a body on its feet, or `None` for one it never does.
  pub(crate) fn find_shove_speed(&self, is_player: bool) -> Option<f32> {
    match self {
      Self::Blast(blast) => Some(blast.shove),
      Self::Blow(blow) if is_player => Some(blow.player_shove),
      Self::Blow(blow) => Some(blow.creature_shove),
      Self::Shot(shot) => (!is_player).then_some(shot.creature_shove),
      Self::None => None,
    }
  }

  /// Returns the factor on the impulse of a hit that kills a creature of `build`: 1 for a blast.
  pub(crate) fn get_fatal_factor(&self, build: &BodyBuild) -> f32 {
    match self {
      Self::Blast(_) | Self::None => 1.0,
      Self::Blow(_) | Self::Shot(_) => build.fatal_factor,
    }
  }

  /// Returns whether it throws a body that is down once more.
  pub(crate) fn throws_fallen(&self) -> bool {
    matches!(self, Self::Blast(_))
  }

  fn describe_rule() -> DefinitionFieldSchema {
    DefinitionFieldSchema::new::<PushRule>("rule", "Rule of the push, which picks the speeds beside it.")
  }

  /// Returns the speeds that `rule` takes.
  fn describe_speeds(rule: PushRule) -> &'static DefinitionSchema {
    static NO_SPEEDS: DefinitionSchema = DefinitionSchema {
      name: "no_speeds",
      help: "No speeds, as nobody is moved.",
      fields: Vec::new(),
      variants: None,
    };

    match rule {
      PushRule::Blast => BlastPush::describe(),
      PushRule::Blow => BlowPush::describe(),
      PushRule::Shot => ShotPush::describe(),
      PushRule::None => &NO_SPEEDS,
    }
  }
}

impl DefinitionPart for HitPush {
  fn describe() -> &'static DefinitionSchema {
    static SCHEMA: LazyLock<DefinitionSchema> = LazyLock::new(|| {
      let rule: DefinitionFieldSchema = HitPush::describe_rule();

      DefinitionSchema {
        name: "hit_push",
        help: "Push that a damage type gives the body it hits.",
        fields: vec![rule],
        variants: Some(DefinitionVariants {
          field: rule.name,
          variants: [PushRule::Blast, PushRule::Blow, PushRule::Shot, PushRule::None]
            .into_iter()
            .map(|rule| DefinitionVariant {
              name: rule.get_name(),
              schema: HitPush::describe_speeds(rule),
            })
            .collect(),
          is_call: false,
        }),
      }
    });

    &SCHEMA
  }

  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self> {
    Some(match reader.read(&Self::describe_rule())? {
      PushRule::Blast => Self::Blast(BlastPush::read(reader)?),
      PushRule::Blow => Self::Blow(BlowPush::read(reader)?),
      PushRule::Shot => Self::Shot(ShotPush::read(reader)?),
      PushRule::None => Self::None,
    })
  }
}

impl DefinitionItem for HitPush {
  fn describe_item() -> DefinitionShape {
    DefinitionShape::Part(Self::describe)
  }

  fn describe_list() -> DefinitionShape {
    DefinitionShape::Records(Self::describe)
  }

  fn read_item(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    reader.read_part(field)
  }

  fn read_list(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Vec<Self>> {
    reader.read_parts(field)
  }
}
