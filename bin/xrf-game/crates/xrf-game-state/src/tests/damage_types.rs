//! Damage types of a tree's definitions: their order, how each pushes, the attributes each brings, and what a load
//! refuses.

use xrf_game_attributes::{AttributeId, AttributeModifier, AttributeRange, AttributeRegistry, ModifierOperation};
use xrf_game_contract::{DamageTypeId, DamageTypes};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{DamageRule, DamageRules};
use xrf_game_movement::{BlowPush, HitPush, KnockbackRule};
use xrf_game_weapons::WeaponAttribute;

use crate::damage::damage_type_definitions::DamageTypeDefinitions;
use crate::fixtures::definition_fixtures::{create_loader, read_definitions};
use crate::spawn::game_definitions::GameDefinitions;

fn list_issues(definitions: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = create_loader(definitions);

  GameDefinitions::read(&mut loader, None);
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn numbers_types_by_their_order_then_their_name_and_reads_the_speeds_of_each_push() {
  let definitions: GameDefinitions = read_definitions(
    "[damage_type.bullet]\norder = 70\narmor = plates\npush.rule = none\n\
     [damage_type.my_mod.frost]\norder = 10\narmor = flat\npush.rule = none\n\
     [damage_type.cut]\norder = 10\narmor = flat\n\
     push = { rule = blow, player_shove = 0.5, creature_shove = 2, knockdown = 3 }\nstops_player = true\n",
  );
  let damage_types: &DamageTypeDefinitions = &definitions.damage_types;
  let names: &DamageTypes = damage_types.get_names();

  assert_eq!(
    names.iter().map(|(_, name)| name).collect::<Vec<&str>>(),
    ["cut", "my_mod.frost", "bullet"]
  );
  let find = |name: &str| -> DamageTypeId { names.find(name).expect("a damage type") };

  assert_eq!(names.find("lost"), None);

  for (id, name) in names.iter() {
    assert_eq!(names.find(name), Some(id));
    assert_eq!(names.get_name(id), Some(name));
  }

  assert_eq!(
    damage_types.get_knockback(find("cut")),
    KnockbackRule {
      push: HitPush::Blow(BlowPush {
        player_shove: 0.5,
        creature_shove: 2.0,
        knockdown: 3.0,
      }),
      stops_player: true,
    }
  );
  assert_eq!(damage_types.get_knockback(find("bullet")), KnockbackRule::NONE);
}

#[test]
fn refuses_a_type_that_fills_what_no_creature_holds_or_lacks_a_speed_of_its_push() {
  assert_eq!(
    list_issues(
      "[damage_type.fear]\norder = 1\narmor = none\nfills = health\npush.rule = none\n\
       [damage_type.fumes]\norder = 2\narmor = none\nfills = radiation\npush.rule = none\npush.shove = 1\n\
       [damage_type.gust]\norder = 3\narmor = none\npush.rule = blast\n\
       [damage_type.soot]\norder = 4\narmor = none\nfills = sootiness\npush.rule = none\n",
    ),
    [
      "definitions.ltx:4: failure: [damage_type.fear] fills: is 'health', which a hit cannot add to: it adds to \
       'satiety', 'radiation' or 'alcohol'",
      "definitions.ltx:11: warning: [damage_type.fumes] push.shove: nothing reads it",
      "definitions.ltx:15: failure: [damage_type.gust] push.shove: is missing",
      "definitions.ltx:19: failure: [damage_type.soot] fills: 'sootiness' is no attribute of this game",
    ]
  );
}

#[test]
fn brings_an_immunity_and_a_protection_for_each_type_which_effects_change() {
  const FROST: &str = "[damage_type.my_mod.frost]\norder = 1\narmor = none\npush.rule = none\n";

  let definitions: GameDefinitions = read_definitions(&format!(
    "{FROST}[effect.fur]\nduration = infinite\n\
     modifiers.1 = {{ attribute = immunity_my_mod.frost, magnitude = -0.5 }}\n\
     modifiers.2 = {{ attribute = protection_my_mod.frost, magnitude = 0.1 }}\n"
  ));
  let attributes: &AttributeRegistry = &definitions.attributes;
  let find = |name: &str| attributes.find(name).expect("an attribute");
  let range_of = |attribute: AttributeId| attributes.get(attribute).map(|known| known.range);
  let immunity: AttributeId = find("immunity_my_mod.frost");
  let protection: AttributeId = find("protection_my_mod.frost");
  let add = |attribute: AttributeId, magnitude: f32| AttributeModifier {
    attribute,
    operation: ModifierOperation::Add,
    magnitude,
  };

  assert_eq!(
    attributes.len(),
    AttributeRegistry::default().len() + WeaponAttribute::ALL.len() + 2
  );
  assert_eq!(range_of(immunity), Some(AttributeRange::NON_NEGATIVE));
  assert_eq!(range_of(protection), Some(AttributeRange::ANY));
  assert_eq!(
    definitions
      .effects
      .find("fur")
      .and_then(|effect| definitions.effects.get(effect))
      .map(|effect| effect.modifiers.as_slice()),
    Some([add(immunity, -0.5), add(protection, 0.1)].as_slice())
  );
  assert_eq!(
    list_issues(&format!(
      "{FROST}[effect.fur]\nduration = infinite\n\
       modifiers.1 = {{ attribute = immunity_my_mod.frozt, magnitude = -0.5 }}\n"
    )),
    [
      "definitions.ltx:7: failure: [effect.fur] modifiers.1.attribute: 'immunity_my_mod.frozt' is no attribute of this \
       game; did you mean 'immunity_my_mod.frost'?"
    ]
  );
}

#[test]
fn derives_a_type_with_the_attributes_of_both_and_only_from_one_that_derives_from_none() {
  const BURN: &str = "[damage_type.burn]\norder = 1\narmor = flat\nis_bone_scaled = true\npush.rule = none\n";
  const FROST: &str = "[damage_type.frost]\norder = 2\nderives_from = burn\narmor = flat\npush.rule = none\n";

  let definitions: GameDefinitions = read_definitions(&format!("{BURN}{FROST}"));
  let rules: DamageRules = definitions.damage_types.get_rules(&definitions.attributes);
  let frost: &DamageRule = rules.find("frost").expect("frost");
  let find = |name: &str| definitions.attributes.find(name).expect("an attribute");

  assert_eq!(frost.derives_from.as_deref(), Some("burn"));
  assert_eq!(frost.immunities, [find("immunity_frost"), find("immunity_burn")]);
  assert_eq!(frost.protections, [find("protection_frost"), find("protection_burn")]);
  assert!(!frost.is_bone_scaled, "its own fields are its own");

  let derive = |name: &str, base: &str| {
    format!("[damage_type.{name}]\norder = 3\nderives_from = {base}\narmor = flat\npush.rule = none\n")
  };

  for (types, expected) in [
    (
      derive("rime", "frost"),
      "[damage_type.rime] derives_from: is 'frost', which derives from a type itself",
    ),
    (
      derive("rime", "rime"),
      "[damage_type.rime] derives_from: is 'rime', which derives from a type itself",
    ),
    (derive("rime", "frozt"), "nothing declares [damage_type.frozt]"),
  ] {
    let issues: Vec<String> = list_issues(&format!("{BURN}{FROST}{types}"));

    assert!(
      issues.len() == 1 && issues[0].contains(expected),
      "{expected}: {issues:?}"
    );
  }
}

#[test]
fn reports_a_type_that_does_not_read_without_the_effects_that_name_its_attributes() {
  assert_eq!(
    list_issues(
      "[damage_type.frost]\norder = 1\narmor = none\npush.rule = blast\n\
       [effect.fur]\nduration = infinite\nmodifiers.1 = { attribute = immunity_frost, magnitude = -0.5 }\n",
    ),
    ["definitions.ltx:4: failure: [damage_type.frost] push.shove: is missing"]
  );
}
