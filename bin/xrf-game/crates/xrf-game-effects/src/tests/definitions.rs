use std::time::Duration;

use xrf_game_attributes::{AttributeId, AttributeModifier, ModifierOperation};
use xrf_game_definition::DefinitionValue;
use xrf_game_serialization::StateKeySpace;

use crate::definition::effect::Effect;
use crate::definition::effect_clock::EffectClock;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_id::EffectId;
use crate::definition::effect_stacking::EffectStacking;
use crate::definition::stack_policy::StackPolicy;
use crate::tests::fixtures::{definitions, read};

#[test]
fn reads_an_effect_whole_and_by_its_defaults() {
  let (definitions, issues) = read(
    "\
[effect.rage]
duration = 2.5
clock = game
modifiers.1.attribute = power_restore
modifiers.1.operation = multiply
modifiers.1.magnitude = 1.5
stacking.group = mood
stacking.policy = stack
stacking.limit = 3

[effect.worn]
duration = infinite

[effect.nothing]
",
  );
  let get = |name: &str| definitions.find(name).and_then(|effect| definitions.get(effect));

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    get("rage"),
    Some(&Effect {
      duration: EffectDuration::HasDuration(Duration::from_millis(2_500)),
      clock: EffectClock::Game,
      changes: Vec::new(),
      modifiers: vec![AttributeModifier {
        attribute: AttributeId::POWER_RESTORE,
        operation: ModifierOperation::Multiply,
        magnitude: 1.5,
      }],
      stacking: EffectStacking {
        group: Some(String::from("mood")),
        policy: StackPolicy::Stack,
        limit: Some(3),
      },
    })
  );
  assert_eq!(
    get("worn").map(|effect| effect.duration),
    Some(EffectDuration::Infinite)
  );
  assert_eq!(
    get("nothing"),
    Some(&Effect {
      duration: EffectDuration::Instant,
      clock: EffectClock::Simulation,
      changes: Vec::new(),
      modifiers: Vec::new(),
      stacking: EffectStacking::default(),
    })
  );
}

#[test]
fn a_duration_takes_exactly_the_seconds_it_describes() {
  let parse = |text: &str| <EffectDuration as DefinitionValue>::parse(text);

  for text in ["0.001", "1000000000"] {
    assert!(parse(text).is_ok(), "{text}");
  }

  for text in ["0", "0.0009", "1000001000", "1e20", "nan", "inf", "-1"] {
    assert!(parse(text).is_err(), "{text}");
  }
}

#[test]
fn fails_what_would_change_nothing_at_the_line_that_says_it() {
  let (_, issues) = read(
    "\
[effect.food]
changes.1.attribute = satiety
changes.1.amount = 1
changes.2.attribute = health_restore
changes.2.amount = 1

[effect.health]
duration = infinite
clock = game
modifiers.1.attribute = health
modifiers.1.magnitude = 1

[effect.lost]
modifiers.1.attribute = radiation
modifiers.1.magnitude = 1
stacking.limit = 2

[effect.short]
duration = 0

[effect.typo]
changes.1.attribute = helth
changes.1.amount = 1
",
  );
  let starts: [&str; 7] = [
    "effects.ltx:4: failure: [effect.food] changes.2.attribute: is a rate or a factor",
    "effects.ltx:9: failure: [effect.health] clock: runs a duration in seconds",
    "effects.ltx:10: failure: [effect.health] modifiers.1.attribute: is a value no system reads modifiers of",
    "effects.ltx:14: failure: [effect.lost] modifiers: hold while an effect lasts, and this one is instant",
    "effects.ltx:16: failure: [effect.lost] stacking.limit: counts only under the 'stack' policy",
    "effects.ltx:19: failure: [effect.short] duration: '0' is neither a number of seconds from 0.001 to 1000000000",
    "effects.ltx:22: failure: [effect.typo] changes.1.attribute: 'helth' is no attribute of this game",
  ];

  assert_eq!(issues.len(), starts.len(), "{issues:?}");

  for (issue, start) in issues.iter().zip(starts) {
    assert!(issue.starts_with(start), "{issue} is not {start}");
  }

  assert!(issues[6].contains("'health'"), "names the nearest: {}", issues[6]);
}

#[test]
fn stands_effects_of_one_group_in_for_each_other_and_an_ungrouped_one_for_itself() {
  let definitions: EffectDefinitions = definitions();
  let find = |name: &str| definitions.find(name).expect("a defined effect");
  let is_same = |one: &str, other: &str| definitions.is_same_stack(find(one), find(other));

  assert!(is_same("bread_health", "medkit_health"));
  assert!(!is_same("medkit_health", "medkit_bleeding"));
  assert!(is_same("drug_booster", "drug_booster"));
  assert!(!is_same("drug_booster", "stacking"), "neither names a group");
}

#[test]
fn finds_every_effect_by_the_name_a_save_keeps() {
  let definitions: EffectDefinitions = definitions();
  let keys: &dyn StateKeySpace = definitions.get_key_space();
  let count: u32 = keys.get_count();

  assert_eq!(count, 11);

  for index in 0..count {
    let name: &str = keys.find_key(index).expect("a name");
    let effect: EffectId = definitions.find(name).expect("found by it");

    assert_eq!(keys.find_index(name), Some(index));
    assert_eq!(definitions.get_name(effect), Some(name));
  }

  assert_eq!(definitions.find("cake"), None);
}
