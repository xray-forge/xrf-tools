use xrf_game_definition::DefinitionValue;

use crate::attribute::attribute_base::AttributeBase;
use crate::attribute::attribute_definition::AttributeDefinition;
use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_range::AttributeRange;
use crate::attribute::attribute_registry::AttributeRegistry;

#[test]
fn finds_each_built_in_attribute_at_its_constant() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let named: [(&str, AttributeId); 6] = [
    ("satiety", AttributeId::SATIETY),
    ("health", AttributeId::HEALTH),
    ("health_restore", AttributeId::HEALTH_RESTORE),
    ("carry_weight", AttributeId::CARRY_WEIGHT),
    ("immunity_wound", AttributeId::IMMUNITY_WOUND),
    ("protection_chemical_burn", AttributeId::PROTECTION_CHEMICAL_BURN),
  ];

  for (name, id) in named {
    assert_eq!(registry.find(name), Some(id), "{name}");
    assert_eq!(AttributeId::parse(name), Ok(id), "a definition file names it so");
    assert_eq!(registry.get(id).map(|definition| &*definition.name), Some(name));
  }

  assert_eq!(registry.len(), 23);
  assert_eq!(
    registry.get(AttributeId::SATIETY).map(|definition| definition.base),
    Some(AttributeBase::Stored { default: 1.0 })
  );
}

#[test]
fn declares_a_new_attribute_after_the_built_in_ones_and_refuses_a_taken_name() {
  let mut registry: AttributeRegistry = AttributeRegistry::default();
  let psy: Option<AttributeId> = registry.declare(AttributeDefinition::stored(
    "psy_health",
    "How sane a creature is",
    1.0,
    AttributeRange::SHARE,
  ));

  assert_eq!(psy.map(AttributeId::get_index), Some(23));
  assert_eq!(registry.find("psy_health"), psy);
  assert_eq!(
    registry.declare(AttributeDefinition::configured(
      "satiety",
      "A name taken",
      AttributeRange::ANY
    )),
    None
  );
  assert_eq!(registry.len(), 24);
}
