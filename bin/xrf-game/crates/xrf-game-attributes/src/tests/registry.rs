use xrf_game_definition::DefinitionValue;

use crate::attribute::attribute_base::AttributeBase;
use crate::attribute::attribute_definition::AttributeDefinition;
use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_name::AttributeName;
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
    ("radiation_gain", AttributeId::RADIATION_GAIN),
    ("satiety_restore", AttributeId::SATIETY_RESTORE),
  ];

  for (name, id) in named {
    assert_eq!(registry.find(name), Some(id), "{name}");
    assert_eq!(
      AttributeName::parse(name).and_then(|name| registry.resolve(&name)),
      Ok(id),
      "a definition file names it so"
    );
    assert_eq!(registry.get(id).map(|definition| &*definition.name), Some(name));
  }

  assert_eq!(registry.len(), 13);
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

  assert_eq!(psy.map(AttributeId::get_index), Some(13));
  assert_eq!(registry.find("psy_health"), psy);
  assert_eq!(
    registry.resolve(&AttributeName::new("psi_health")),
    Err(String::from(
      "'psi_health' is no attribute of this game; did you mean 'psy_health'?"
    ))
  );
  assert_eq!(
    registry.declare(AttributeDefinition::configured(
      "satiety",
      "A name taken",
      AttributeRange::ANY
    )),
    None
  );
  assert_eq!(registry.len(), 14);
}

#[test]
fn sorts_attributes_alike_in_registries_that_number_them_otherwise() {
  let sort_names = |names: [&'static str; 4]| -> Vec<String> {
    let mut registry: AttributeRegistry = AttributeRegistry::default();

    for name in names {
      registry.declare(AttributeDefinition::configured(name, "A factor", AttributeRange::ANY));
    }

    let mut ids: Vec<AttributeId> = names
      .into_iter()
      .chain(["satiety", "carry_weight"])
      .filter_map(|name| registry.find(name))
      .collect();

    ids.sort();
    ids
      .into_iter()
      .filter_map(|id| registry.get(id).map(|definition| definition.name.to_string()))
      .collect()
  };
  let sorted: Vec<String> = sort_names(["a", "b", "c", "d"]);

  assert_eq!(sorted.len(), 6);
  assert_eq!(sorted[..2], ["satiety", "carry_weight"]);
  assert_eq!(sort_names(["d", "b", "a", "c"]), sorted);
}
