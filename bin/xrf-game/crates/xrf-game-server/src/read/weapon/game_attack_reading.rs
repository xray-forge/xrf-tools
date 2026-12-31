use std::borrow::Cow;

use serde::Serialize;
use xrf_game_inventory::Inventory;
use xrf_game_objects::{EntityName, ObjectId, ObjectItem, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_game_weapons::{
  AmmoDefinition, ShotSetup, ShotValues, StrikeValues, WeaponAttack, WeaponAttribute, WeaponConfig, WeaponConfigKey,
  WeaponConfigs, WeaponHand, WeaponHolder, WeaponModifiers, Weapons,
};

use crate::read::weapon::game_attack_value_reading::GameAttackValueReading;

/// One way a weapon attacks, as it would now: each value of its next shot or strike with what makes it so.
///
/// A weapon that a creature carries is read as that creature would use it, and any other as the player would. An attack
/// that is not in use is read as from the hip, without the holder's share of the dispersion, which its stance and
/// movement make only as it holds the weapon.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAttackReading {
  /// Way it attacks: `gun`, `throw` or `strike`.
  pub(crate) kind: &'static str,
  /// Whether it is the second attack.
  pub(crate) is_second: bool,
  /// Whether the weapon is in the hand of the creature that carries it, in this attack.
  pub(crate) is_in_use: bool,
  /// Entity of the attachment with the second attack; null for an attack of the weapon itself.
  pub(crate) attachment: Option<String>,
  /// Entity of the loaded round, or of the type that an empty magazine last held; null for an attack without rounds.
  pub(crate) ammo: Option<String>,
  /// Bullets of the round; null for an attack without bullets.
  pub(crate) pellets: Option<u32>,
  /// Entity of the projectile that the round launches; null for bullets.
  pub(crate) projectile: Option<String>,
  /// Chance, from 0 to 1, that a shot jams at the condition now, before a script's `weapon.misfire` hook. Null for an
  /// attack that does not jam.
  pub(crate) jam_chance: Option<f32>,
  /// Condition that the first shot of a pull takes off; null for an attack that does not wear the weapon.
  pub(crate) condition_lost: Option<f32>,
  /// Values of the shot or the strike; empty for a throw. Those of bullets are left out for a round with a projectile.
  pub(crate) values: Vec<GameAttackValueReading>,
}

impl GameAttackReading {
  /// Reads the attacks of `weapon`, its own first; empty for an object that is no weapon.
  pub(crate) fn list(state: &GameState, weapon: ObjectId) -> Vec<Self> {
    let objects: &ObjectRegistry = &state.world.objects;
    let Some(entity) = objects.get_entity(weapon) else {
      return Vec::new();
    };
    let fitted: Vec<ObjectId> = state.get_inventory().list_fitted(objects, weapon);

    [
      Some(WeaponAttack::Primary),
      Weapons::find_secondary(&state.static_data.weapons, entity, objects, &fitted),
    ]
    .into_iter()
    .flatten()
    .filter_map(|attack| Self::read(state, weapon, attack))
    .collect()
  }

  /// Reads `attack` of `weapon`; `None` for an object that is no weapon.
  pub(crate) fn read(state: &GameState, weapon: ObjectId, attack: WeaponAttack) -> Option<Self> {
    let configs: &WeaponConfigs = &state.static_data.weapons;
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let key: WeaponConfigKey = Weapons::get_attack_key(
      configs,
      objects.get_entity(weapon)?,
      attack,
      objects,
      &inventory.list_fitted(objects, weapon),
    );
    let config: &WeaponConfig = configs.find(&key)?;

    let holder: ObjectId = objects
      .find_carrier(weapon)
      .filter(|carrier| objects.get_creatures().contains(*carrier))
      .unwrap_or(state.world.player);
    let armed: Option<(&WeaponHolder, &WeaponHand)> = state
      .world
      .stores
      .weapons
      .holders
      .get(holder)
      .and_then(|row| Some((row, row.hand.as_ref()?)))
      .filter(|(_, hand)| hand.item == weapon && hand.attack == attack);
    let modifiers: WeaponModifiers<'_> = WeaponModifiers {
      registry: &state.static_data.attributes,
      objects,
      worn: &inventory,
      fitted_item: attack.get_fitted_item(weapon),
      holder,
      holder_row: state.world.stores.attributes.get(holder),
    };
    let damage_dealt: f32 = Weapons::get_damage_dealt(holder, state.world.player, state.difficulty.damage_dealt);
    let reading: Self = Self {
      kind: "throw",
      is_second: attack.is_second(),
      is_in_use: armed.is_some(),
      attachment: key
        .attachment
        .filter(|_| key.is_secondary)
        .map(|attachment| attachment.to_string()),
      ammo: None,
      pellets: None,
      projectile: None,
      jam_chance: None,
      condition_lost: None,
      values: Vec::new(),
    };

    if config.strike.is_some() {
      let StrikeValues { power, impulse } = StrikeValues::weigh(&modifiers, config, damage_dealt);

      return Some(Self {
        kind: "strike",
        values: vec![
          GameAttackValueReading::of_attribute(WeaponAttribute::HitPower, &power, &modifiers, None),
          GameAttackValueReading::of_attribute(WeaponAttribute::Impulse, &impulse, &modifiers, None),
        ],
        ..reading
      });
    }

    if !config.is_gun() {
      return Some(reading);
    }

    let round: Option<&EntityName> = config.get_loaded_ammo(
      objects
        .get_magazine(attack.get_magazine(weapon))
        .map_or(0, |magazine| magazine.ammo_type),
    );
    let ammo: Cow<'_, AmmoDefinition> = round.map_or_else(Cow::default, |round| configs.get_ammo(round));
    let condition: f32 = objects
      .get_items()
      .get(attack.get_source(weapon))
      .map_or(ObjectItem::NEW_CONDITION, |item| item.condition);
    let worn: f32 = config.get_worn_condition(condition, 1, &ammo);
    let values: ShotValues = ShotValues::weigh(
      &modifiers,
      config,
      &ammo,
      &ShotSetup {
        condition: worn,
        holder_dispersion: armed.map_or(0.0, |(row, _)| row.dispersion.holder),
        damage_dealt,
        is_aiming: armed.is_some_and(|(_, hand)| hand.is_aiming),
      },
    );
    let has_bullets: bool = ammo.projectile.is_none();

    Some(Self {
      kind: "gun",
      ammo: round.map(EntityName::to_string),
      pellets: has_bullets.then_some(ammo.pellets),
      projectile: ammo
        .projectile
        .as_ref()
        .map(|projectile| String::from(projectile.get_name())),
      jam_chance: (!attack.is_second()).then(|| config.misfire.get_probability(condition)),
      condition_lost: Some(config.get_wear(1) * ammo.wear_factor).filter(|lost| *lost > 0.0),
      values: Self::list_values(&values, &modifiers, round, has_bullets),
      ..reading
    })
  }

  /// Describes the attack in one line, then its values.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut first: String = format!(
      "{}{}: {}",
      if self.is_second { "second attack" } else { "attack" },
      self
        .attachment
        .as_ref()
        .map_or_else(String::new, |attachment| format!(" of {attachment}")),
      self.kind
    );

    if let Some(ammo) = &self.ammo {
      first.push_str(&format!(" with {ammo}"));
    }

    if let Some(projectile) = &self.projectile {
      first.push_str(&format!(", launches {projectile}"));
    }

    if self.kind == "gun" && !self.is_in_use {
      first.push_str(", not in use, so without its holder's dispersion");
    }

    std::iter::once(first)
      .chain(self.describe_values().into_iter().map(|line| format!("  {line}")))
      .collect()
  }

  /// Describes the values, one a line, then the pellets, the jams and the wear.
  pub(crate) fn describe_values(&self) -> Vec<String> {
    let mut lines: Vec<String> = self.values.iter().map(GameAttackValueReading::describe).collect();

    lines.extend(
      self
        .pellets
        .filter(|pellets| *pellets > 1)
        .map(|pellets| format!("{pellets} pellets, each with these values")),
    );

    lines.extend(
      self
        .jam_chance
        .map(|chance| format!("jams {:.1}% of shots", chance * 100.0)),
    );
    lines.extend(self.condition_lost.map(|lost| format!("a shot wears it by {lost:.5}")));

    lines
  }

  /// Lists the readings of `values`, those of bullets where the round `has_bullets`.
  fn list_values(
    values: &ShotValues,
    modifiers: &WeaponModifiers<'_>,
    round: Option<&EntityName>,
    has_bullets: bool,
  ) -> Vec<GameAttackValueReading> {
    let read = |attribute: WeaponAttribute| {
      let value = match attribute {
        WeaponAttribute::HitPower => &values.power,
        WeaponAttribute::Impulse => &values.impulse,
        WeaponAttribute::BulletSpeed => &values.speed,
        WeaponAttribute::Dispersion => &values.dispersion,
        WeaponAttribute::Recoil => &values.climb,
        WeaponAttribute::RecoilIncrement => &values.climb_increment,
      };

      GameAttackValueReading::of_attribute(attribute, value, modifiers, round)
    };
    let mut readings: Vec<GameAttackValueReading> = Vec::new();

    if has_bullets {
      readings.extend([
        read(WeaponAttribute::HitPower),
        GameAttackValueReading::of("armor_piercing", None, &values.armor_piercing, round),
        read(WeaponAttribute::Impulse),
        read(WeaponAttribute::BulletSpeed),
        GameAttackValueReading::of("range", Some("m"), &values.range, round),
        read(WeaponAttribute::Dispersion),
      ]);
    }

    readings.extend([read(WeaponAttribute::Recoil), read(WeaponAttribute::RecoilIncrement)]);

    readings
  }
}
