use xrf_game_attributes::{
  AttributeDefinition, AttributeId, AttributeModifier, AttributeRange, AttributeRegistry, ModifierOperation,
};

use crate::definition::attribute_change::AttributeChange;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_refusal::EffectRefusal;
use crate::definition::effect_stacking::EffectStacking;
use crate::definition::stack_policy::StackPolicy;

/// An instant effect keyed `key` making `changes`.
fn instant(key: &str, changes: Vec<AttributeChange>) -> EffectDefinition {
  EffectDefinition {
    key: String::from(key),
    duration: EffectDuration::Instant,
    changes,
    modifiers: Vec::new(),
    stacking: EffectStacking {
      group: String::from(key),
      policy: StackPolicy::Replace,
    },
  }
}

/// An effect keyed `key` lasting until taken off, putting an addition on `attribute`.
fn lasting(key: &str, attribute: AttributeId) -> EffectDefinition {
  EffectDefinition {
    duration: EffectDuration::Infinite,
    modifiers: vec![AttributeModifier {
      attribute,
      operation: ModifierOperation::Add,
      magnitude: 1.0,
    }],
    ..instant(key, Vec::new())
  }
}

fn change(attribute: AttributeId) -> AttributeChange {
  AttributeChange { attribute, amount: 0.5 }
}

#[test]
fn takes_instant_changes_to_values_and_modifiers_on_what_is_read() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let mut definitions: EffectDefinitions = EffectDefinitions::default();
  let changes: Vec<AttributeChange> = vec![change(AttributeId::SATIETY), change(AttributeId::HEALTH)];

  assert!(definitions.add(instant("food", changes), &registry).is_ok());
  assert!(
    definitions
      .add(lasting("rate", AttributeId::HEALTH_RESTORE), &registry)
      .is_ok()
  );
  assert!(
    definitions
      .add(lasting("store", AttributeId::RADIATION), &registry)
      .is_ok()
  );
}

#[test]
fn refuses_what_would_change_nothing_and_a_key_taken() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let mut other: AttributeRegistry = AttributeRegistry::default();
  let unknown: AttributeId = other
    .declare(AttributeDefinition::stored("thirst", 1.0, AttributeRange::SHARE))
    .expect("a new attribute");
  let mut definitions: EffectDefinitions = EffectDefinitions::default();

  assert_eq!(
    definitions.add(instant("rate", vec![change(AttributeId::HEALTH_RESTORE)]), &registry),
    Err(EffectRefusal::NotChangeable {
      key: String::from("rate"),
      attribute: String::from("health.restore"),
    })
  );
  assert_eq!(
    definitions.add(lasting("health", AttributeId::HEALTH), &registry),
    Err(EffectRefusal::NotModifiable {
      key: String::from("health"),
      attribute: String::from("health"),
    })
  );
  assert!(matches!(
    definitions.add(lasting("thirst", unknown), &registry),
    Err(EffectRefusal::NotModifiable { .. })
  ));
  assert!(definitions.is_empty(), "nothing refused is kept");

  definitions
    .add(instant("food", vec![change(AttributeId::SATIETY)]), &registry)
    .expect("added");

  assert_eq!(
    definitions.add(instant("food", Vec::new()), &registry),
    Err(EffectRefusal::KeyTaken {
      key: String::from("food"),
    })
  );
}

#[test]
fn an_item_applies_the_definitions_kept_and_tells_those_refused() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let mut definitions: EffectDefinitions = EffectDefinitions::default();
  let refused: Vec<EffectRefusal> = definitions.add_item(
    "pill",
    vec![
      instant("pill", vec![change(AttributeId::HEALTH)]),
      lasting("pill:power", AttributeId::POWER),
    ],
    &registry,
  );

  assert_eq!(refused.len(), 1);
  assert_eq!(definitions.get_item("pill"), [definitions.find("pill").expect("kept")]);
  assert_eq!(
    refused[0].to_string(),
    "effect 'pill:power' modifies 'power', whose modifiers no system reads"
  );
}
