use std::sync::LazyLock;

use serde::Serialize;
use xrf_game_definition::{
  DefinitionChoice, DefinitionFieldSchema, DefinitionItem, DefinitionPart, DefinitionReader, DefinitionSchema,
  DefinitionShape, DefinitionVariant, DefinitionVariants,
};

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
  fn describe_rule() -> DefinitionFieldSchema {
    DefinitionFieldSchema::new::<PushRule>("rule", "Rule of the push, which picks the speeds beside it.")
  }

  /// Returns the speeds that `rule` takes.
  fn describe_speeds(rule: PushRule) -> &'static DefinitionSchema {
    static NO_SPEEDS: DefinitionSchema = DefinitionSchema {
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
