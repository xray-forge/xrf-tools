//! What a shot and a strike are weighed by, source by source.

use xrf_game_attributes::{AttributeModifier, ModifierOperation, SourcedModifier};
use xrf_game_objects::{EntityName, ObjectId};

use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::attribute::weapon_modifiers::WeaponModifiers;
use crate::shot::attack_modifier::AttackModifier;
use crate::shot::attack_source::AttackSource;
use crate::shot::attack_value::AttackValue;
use crate::shot::shot_setup::ShotSetup;
use crate::shot::shot_values::ShotValues;
use crate::shot::strike_values::StrikeValues;
use crate::tests::fixtures::{AP, KNIFE, RIFLE};
use crate::tests::scene::Scene;

fn multiply(source: AttackSource, magnitude: f32) -> AttackModifier {
  AttackModifier {
    source,
    operation: ModifierOperation::Multiply,
    magnitude,
  }
}

fn read_modifiers(scene: &Scene, weapon: ObjectId) -> WeaponModifiers<'_> {
  WeaponModifiers {
    registry: &scene.attributes,
    objects: &scene.objects,
    worn: &scene.inventory,
    fitted_item: Some(weapon),
    holder: scene.player,
    holder_row: None,
  }
}

// The armour-piercing round scales the hit by 1.1 and the dispersion by 0.8, and pierces at 0.3, which the rifle
// scales by 1.5.
#[test]
fn a_shot_tells_each_source_that_changed_a_value_in_order_and_none_that_did_not() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);
  let halved: SourcedModifier = SourcedModifier {
    source: rifle,
    modifier: AttributeModifier {
      attribute: scene
        .attributes
        .find(WeaponAttribute::HitPower.get_name())
        .expect("declared"),
      operation: ModifierOperation::Multiply,
      magnitude: 0.5,
    },
  };

  scene.inventory.worn.insert(rifle, vec![halved]);

  let holder: f32 = 1.5_f32.to_radians();
  let values: ShotValues = ShotValues::weigh(
    &read_modifiers(&scene, rifle),
    scene.configs.get(&EntityName::new(RIFLE)).expect("the rifle"),
    &scene.configs.get_ammo(&EntityName::new(AP)),
    &ShotSetup {
      condition: 0.5,
      holder_dispersion: holder,
      damage_dealt: 2.0,
      is_aiming: false,
    },
  );

  assert_eq!(
    values.power,
    AttackValue {
      base: 0.6,
      current: 0.6 * 0.5 * 1.1 * 2.0,
      modifiers: vec![
        multiply(AttackSource::Round, 1.1),
        multiply(AttackSource::DamageDealt, 2.0)
      ],
    },
    "the halving is the attribute's own"
  );
  assert_eq!(
    values.dispersion.modifiers,
    [
      multiply(AttackSource::Round, 0.8),
      multiply(AttackSource::Wear, 2.0),
      AttackModifier {
        source: AttackSource::Holder,
        operation: ModifierOperation::Add,
        magnitude: holder,
      },
    ]
  );
  assert_eq!(values.dispersion.current, 0.5_f32.to_radians() * 0.8 * 2.0 + holder);
  assert_eq!(
    (values.armor_piercing.base, values.armor_piercing.modifiers.as_slice()),
    (0.3, [multiply(AttackSource::Weapon, 1.5)].as_slice())
  );
  assert_eq!(values.impulse.modifiers, [], "the round leaves it at 120");
  assert_eq!(values.climb.modifiers, [multiply(AttackSource::Round, 2.0)]);
}

#[test]
fn a_strike_tells_what_the_holder_deals_which_leaves_the_push_alone() {
  let mut scene: Scene = Scene::new();
  let knife: ObjectId = scene.give(KNIFE);
  let StrikeValues { power, impulse } = StrikeValues::weigh(
    &read_modifiers(&scene, knife),
    scene.configs.get(&EntityName::new(KNIFE)).expect("the knife"),
    1.5,
  );

  assert_eq!((power.base, power.current), (1.0, 1.5));
  assert_eq!(power.modifiers, [multiply(AttackSource::DamageDealt, 1.5)]);
  assert_eq!((impulse.current, impulse.modifiers), (10.0, Vec::new()));
}
