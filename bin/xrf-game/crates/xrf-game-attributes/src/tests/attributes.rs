use crate::attribute::attribute_definition::AttributeDefinition;
use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_range::AttributeRange;
use crate::attribute::attribute_registry::AttributeRegistry;
use crate::creature::attribute_values::AttributeValues;
use crate::creature::creature_attributes::CreatureAttributes;
use crate::modifier::attribute_aggregate::AttributeAggregate;
use crate::modifier::attribute_modifier::AttributeModifier;
use crate::modifier::modifier_operation::ModifierOperation;

fn aggregate(attribute: AttributeId, modifiers: &[(ModifierOperation, f32)]) -> AttributeAggregate {
  let mut aggregate: AttributeAggregate = AttributeAggregate::new(attribute);

  for (operation, magnitude) in modifiers {
    aggregate.add_modifier(
      &AttributeModifier {
        attribute,
        operation: *operation,
        magnitude: *magnitude,
      },
      1,
    );
  }

  aggregate
}

#[test]
fn reads_a_stored_attribute_at_its_default_until_written_and_holds_it_to_its_range() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let mut row: CreatureAttributes = CreatureAttributes::default();

  assert_eq!(row.get_base(AttributeId::SATIETY, &registry), Some(1.0));
  assert_eq!(row.change_base(AttributeId::SATIETY, -0.25, &registry), Some(0.75));
  assert_eq!(row.change_base(AttributeId::RADIATION, 2.0, &registry), Some(1.0));
  assert_eq!(row.set_base(AttributeId::SATIETY, -1.0, &registry), Some(0.0));
  assert_eq!(
    AttributeValues::new(&registry, Some(&row)).get_value(AttributeId::SATIETY),
    0.0
  );
  assert_eq!(
    AttributeValues::new(&registry, None).get_value(AttributeId::SATIETY),
    1.0
  );
}

#[test]
fn writes_no_base_for_an_attribute_another_system_or_a_config_keeps() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let mut row: CreatureAttributes = CreatureAttributes::default();

  assert_eq!(row.set_base(AttributeId::HEALTH, 0.5, &registry), None);
  assert_eq!(row.set_base(AttributeId::HEALTH_RESTORE, 0.5, &registry), None);
  assert!(row.is_default());
}

#[test]
fn adds_every_modifier_to_the_base_before_multiplying() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let mut row: CreatureAttributes = CreatureAttributes::default();

  row.set_aggregates(vec![aggregate(
    AttributeId::HEALTH_RESTORE,
    &[
      (ModifierOperation::Multiply, 2.0),
      (ModifierOperation::Add, 0.01),
      (ModifierOperation::Add, 0.02),
    ],
  )]);

  let values: AttributeValues<'_> = AttributeValues::new(&registry, Some(&row));

  assert!((values.get_current(AttributeId::HEALTH_RESTORE, 0.001) - 0.062).abs() < 1e-6);
  assert_eq!(values.get_current(AttributeId::WOUNDS_HEALING, 0.3), 0.3);
}

#[test]
fn holds_a_factor_boosted_past_its_base_at_zero() {
  let mut registry: AttributeRegistry = AttributeRegistry::default();
  let immunity: AttributeId = registry
    .declare(AttributeDefinition::configured(
      "immunity_frost",
      "A factor",
      AttributeRange::NON_NEGATIVE,
    ))
    .expect("a free name");
  let mut row: CreatureAttributes = CreatureAttributes::default();

  row.set_aggregates(vec![aggregate(immunity, &[(ModifierOperation::Add, -1.5)])]);

  assert_eq!(
    AttributeValues::new(&registry, Some(&row)).get_current(immunity, 1.0),
    0.0
  );
}

#[test]
fn joins_the_modifiers_of_several_attributes_into_one_value() {
  let mut registry: AttributeRegistry = AttributeRegistry::default();
  let mut declare = |name: &'static str| -> AttributeId {
    registry
      .declare(AttributeDefinition::configured(
        name,
        "A factor",
        AttributeRange::NON_NEGATIVE,
      ))
      .expect("a free name")
  };
  let frost: AttributeId = declare("immunity_frost");
  let burn: AttributeId = declare("immunity_burn");
  let mut row: CreatureAttributes = CreatureAttributes::default();

  row.set_aggregates(vec![
    aggregate(
      frost,
      &[(ModifierOperation::Add, -0.25), (ModifierOperation::Multiply, 0.5)],
    ),
    aggregate(burn, &[(ModifierOperation::Add, -0.25)]),
  ]);

  let values: AttributeValues<'_> = AttributeValues::new(&registry, Some(&row));

  assert_eq!(
    values.get_joined(&[frost, burn], 1.0),
    0.25,
    "every sum before the factor"
  );
  assert_eq!(values.get_joined(&[burn], 1.0), values.get_current(burn, 1.0));
  assert_eq!(values.get_joined(&[burn, frost], 0.25), 0.0, "held to its range");
  assert_eq!(values.get_joined(&[], 1.0), 1.0);
}

#[test]
fn keeps_aggregates_sorted_and_drops_those_that_change_nothing() {
  let mut written: CreatureAttributes = CreatureAttributes::default();
  let mut reversed: CreatureAttributes = CreatureAttributes::default();
  let carry: AttributeAggregate = aggregate(AttributeId::CARRY_WEIGHT, &[(ModifierOperation::Add, 20.0)]);
  let restore: AttributeAggregate = aggregate(AttributeId::HEALTH_RESTORE, &[(ModifierOperation::Add, 0.01)]);

  written.set_aggregates(vec![restore, carry, AttributeAggregate::new(AttributeId::SATIETY)]);
  reversed.set_aggregates(vec![carry, restore]);

  assert_eq!(written, reversed);
  assert_eq!(written.get_aggregate(AttributeId::SATIETY), None);
}
