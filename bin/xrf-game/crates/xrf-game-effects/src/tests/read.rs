use std::time::Duration;

use xrf_game_attributes::{AttributeId, ModifierOperation};

use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::stack_policy::StackPolicy;
use crate::tests::fixtures::definitions;

/// The definitions `section` applies, in order.
fn item<'a>(definitions: &'a EffectDefinitions, section: &str) -> Vec<&'a EffectDefinition> {
  definitions
    .get_item(section)
    .iter()
    .filter_map(|&effect| definitions.get(effect))
    .collect()
}

#[test]
fn reads_an_instant_effect_and_one_lasting_effect_a_booster_above_zero() {
  let definitions: EffectDefinitions = definitions();
  let bread: Vec<&EffectDefinition> = item(&definitions, "bread");

  assert_eq!(bread.len(), 2);
  assert_eq!(bread[0].key, "bread");
  assert_eq!(bread[0].duration, EffectDuration::Instant);
  assert_eq!(bread[0].changes.len(), 1);
  assert_eq!(bread[0].changes[0].attribute, AttributeId::SATIETY);
  assert_eq!(bread[1].key, "bread:boost_health_restore");
  assert_eq!(bread[1].duration, EffectDuration::HasDuration(Duration::from_secs(5)));
  assert_eq!(bread[1].stacking.group, "boost_health_restore");
  assert_eq!(bread[1].stacking.policy, StackPolicy::Replace);
  assert_eq!(bread[1].modifiers[0].attribute, AttributeId::HEALTH_RESTORE);
  assert_eq!(bread[1].modifiers[0].operation, ModifierOperation::Add);
}

#[test]
fn reads_a_medkit_with_boosters_alone_and_lowers_an_immunity_by_its_booster() {
  let definitions: EffectDefinitions = definitions();
  let medkit: Vec<&EffectDefinition> = item(&definitions, "medkit");
  let blockade: Vec<&EffectDefinition> = item(&definitions, "drug_psy_blockade");

  assert_eq!(
    medkit
      .iter()
      .map(|definition| definition.key.as_str())
      .collect::<Vec<_>>(),
    ["medkit:boost_health_restore", "medkit:boost_bleeding_restore"]
  );
  assert_eq!(blockade[0].modifiers[0].attribute, AttributeId::IMMUNITY_TELEPATIC);
  assert!((blockade[0].modifiers[0].magnitude + 0.05).abs() < f32::EPSILON);
}

#[test]
fn reads_no_effects_for_a_template_of_zeros_or_a_section_of_another_class() {
  let definitions: EffectDefinitions = definitions();

  assert!(definitions.get_item("booster").is_empty());
  assert!(definitions.get_item("wpn_pm").is_empty());
  assert_eq!(definitions.len(), 9);
}

#[test]
fn reads_the_changes_of_a_scripted_medkit_leaving_out_the_maximum_stamina_it_would_raise() {
  let definitions: EffectDefinitions = definitions();
  let medkit: Vec<&EffectDefinition> = item(&definitions, "medkit_script");

  assert_eq!(medkit.len(), 1);
  assert_eq!(
    medkit[0]
      .changes
      .iter()
      .map(|change| change.attribute)
      .collect::<Vec<_>>(),
    [AttributeId::HEALTH, AttributeId::WOUNDS]
  );
}
