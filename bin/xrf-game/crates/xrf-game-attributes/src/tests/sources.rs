//! Standing modifiers of sources, and the order they add up in.

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_name::AttributeName;
use crate::attribute::attribute_registry::AttributeRegistry;
use crate::creature::attribute_values::AttributeValues;
use crate::creature::creature_attributes::CreatureAttributes;
use crate::modifier::attribute_aggregate::AttributeAggregate;
use crate::modifier::attribute_modifier::AttributeModifier;
use crate::modifier::attribute_modifier_definition::AttributeModifierDefinition;
use crate::modifier::modifier_operation::ModifierOperation;
use crate::source::attribute_source::AttributeSource;
use crate::source::attribute_sources::AttributeSources;
use crate::source::sourced_modifier::SourcedModifier;

/// Gives its modifiers to one creature.
struct Gear(ObjectId, Vec<AttributeModifier>);

impl AttributeSource for Gear {
  fn visit_modifiers(&self, _: &ObjectRegistry, creature: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    for modifier in self.1.iter().filter(|_| creature == self.0) {
      visit(SourcedModifier {
        source: creature,
        modifier: *modifier,
      });
    }
  }
}

fn carry(operation: ModifierOperation, magnitude: f32) -> AttributeModifier {
  AttributeModifier {
    attribute: AttributeId::CARRY_WEIGHT,
    operation,
    magnitude,
  }
}

#[test]
fn adds_the_sum_of_each_source_then_the_effects_and_applies_every_factor_last() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let objects: ObjectRegistry = ObjectRegistry::default();
  let (wearer, other): (ObjectId, ObjectId) = (ObjectId::of_index(1), ObjectId::of_index(2));
  let add = |magnitude: f32| carry(ModifierOperation::Add, magnitude);
  let heal = |magnitude: f32| AttributeModifier {
    attribute: AttributeId::HEALTH_RESTORE,
    ..add(magnitude)
  };
  let outfit: Gear = Gear(
    wearer,
    vec![
      add(0.2),
      heal(0.25),
      carry(ModifierOperation::Multiply, 0.5),
      heal(0.5),
      add(2.7),
    ],
  );
  let belt: Gear = Gear(wearer, vec![add(3.1)]);
  let list: [&dyn AttributeSource; 2] = [&outfit, &belt];
  let sources: AttributeSources<'_> = AttributeSources::new(&registry, &list);
  let mut row: CreatureAttributes = CreatureAttributes::default();
  let mut timed: AttributeAggregate = AttributeAggregate::new(AttributeId::CARRY_WEIGHT);

  timed.add_modifier(&add(0.1), 1);
  row.set_aggregates(vec![timed]);

  let worn: AttributeValues<'_> = sources.read(&objects, wearer, Some(&row));

  assert_eq!(
    worn.get_current(AttributeId::CARRY_WEIGHT, 7.7).to_bits(),
    ((((7.7_f32 + (0.2_f32 + 2.7)) + 3.1) + 0.1) * 0.5).to_bits(),
    "every other order of these numbers ends in other bits"
  );
  assert_eq!(
    worn
      .list_sourced(AttributeId::CARRY_WEIGHT)
      .iter()
      .map(|sourced| sourced.modifier.magnitude)
      .collect::<Vec<f32>>(),
    [0.2, 0.5, 2.7, 3.1],
    "without the effect, which the row keeps in a sum"
  );
  assert_eq!(
    worn.get_current(AttributeId::HEALTH_RESTORE, 0.125),
    0.875,
    "of another attribute, whose modifiers lie among the first one's"
  );
  assert_eq!(
    worn.get_current(AttributeId::POWER_RESTORE, 0.1),
    0.1,
    "of one that nothing modifies"
  );
  assert_eq!(
    sources
      .read(&objects, other, None)
      .get_current(AttributeId::CARRY_WEIGHT, 50.1),
    50.1,
    "of a creature that wears nothing"
  );
}

#[test]
fn scales_a_modifier_toward_one_that_changes_nothing() {
  assert_eq!(
    carry(ModifierOperation::Add, 10.0).scale(0.25),
    carry(ModifierOperation::Add, 2.5)
  );
  assert_eq!(
    carry(ModifierOperation::Multiply, 0.5).scale(0.5),
    carry(ModifierOperation::Multiply, 0.75)
  );
  assert_eq!(
    carry(ModifierOperation::Multiply, 0.5).scale(0.0),
    carry(ModifierOperation::Multiply, 1.0)
  );
}

#[test]
fn resolves_a_written_modifier_only_of_an_attribute_that_modifiers_reach() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let resolve = |attribute: &str| {
    registry.resolve_modifier(&AttributeModifierDefinition {
      attribute: AttributeName::new(attribute),
      operation: ModifierOperation::Add,
      magnitude: 10.0,
    })
  };

  assert_eq!(resolve("carry_weight"), Ok(carry(ModifierOperation::Add, 10.0)));
  assert!(
    resolve("health").is_err_and(|message| message.starts_with("is a value no system reads modifiers of")),
    "health keeps its own value"
  );
  assert!(resolve("carry_wait").is_err_and(|message| message.starts_with("'carry_wait' is no attribute of this game")));
}
