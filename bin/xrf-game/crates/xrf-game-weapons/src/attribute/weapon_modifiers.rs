use std::fmt::{self, Debug, Formatter};

use xrf_game_attributes::{
  AttributeAggregate, AttributeId, AttributeRegistry, AttributeSource, AttributeSources, AttributeValues,
  CreatureAttributes, SourcedModifier,
};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::attribute::weapon_gear::WeaponGear;
use crate::config::weapon_config::WeaponConfig;
use crate::shot::attack_value::AttackValue;

/// Modifiers of a firearm in its holder's hands: those of what is fitted in it, then those of what the holder wears,
/// then the holder's timed effects.
///
/// They are read as they are needed and never kept, so nothing has to change as an attachment is fitted or removed.
#[derive(Clone, Copy)]
pub struct WeaponModifiers<'a> {
  pub registry: &'a AttributeRegistry,
  pub objects: &'a ObjectRegistry,
  /// Modifiers that worn items give. A weapon wears what is fitted in it.
  pub worn: &'a dyn AttributeSource,
  /// Item whose attachments act on the attack in use, as
  /// [`WeaponHand::get_fitted_item`](crate::WeaponHand::get_fitted_item) returns it.
  pub fitted_item: Option<ObjectId>,
  pub holder: ObjectId,
  /// Attribute row of the holder, which sums its timed effects.
  pub holder_row: Option<&'a CreatureAttributes>,
}

impl WeaponModifiers<'_> {
  /// Returns each of `attributes` of the weapon of `config` as it is now, with the recoil of aiming where `is_aiming`.
  /// Angles are in radians.
  ///
  /// Every call lists what is worn anew, so ask for all that is needed at once.
  pub fn get_current<const COUNT: usize>(
    &self,
    attributes: [WeaponAttribute; COUNT],
    config: &WeaponConfig,
    is_aiming: bool,
  ) -> [f32; COUNT] {
    self.read(|values| {
      attributes.map(|attribute| {
        let base: f32 = attribute.get_base(config, is_aiming);
        let Some(id) = self.find_id(attribute) else {
          return base;
        };
        let mut sum: AttributeAggregate = values.get_modifiers(id);

        if attribute.is_angle() {
          sum.add = sum.add.to_radians();
        }

        attribute.get_range().clamp(sum.apply(base))
      })
    })
  }

  /// Returns each of `attributes` as [`get_current`](Self::get_current) does, beside its base.
  pub(crate) fn weigh<const COUNT: usize>(
    &self,
    attributes: [WeaponAttribute; COUNT],
    config: &WeaponConfig,
    is_aiming: bool,
  ) -> [AttackValue; COUNT] {
    let currents: [f32; COUNT] = self.get_current(attributes, config, is_aiming);

    std::array::from_fn(|index| {
      AttackValue::of_attribute(attributes[index].get_base(config, is_aiming), currents[index])
    })
  }

  /// Lists the modifiers that items have on `attribute`, those fitted in the weapon first. Added angles are in degrees.
  pub fn list_sourced(&self, attribute: WeaponAttribute) -> Vec<SourcedModifier> {
    self
      .find_id(attribute)
      .map(|id| self.read(|values| values.list_sourced(id)))
      .unwrap_or_default()
  }

  /// Returns the sum of the holder's timed effects on `attribute`, or `None` without any.
  pub fn get_timed(&self, attribute: WeaponAttribute) -> Option<&AttributeAggregate> {
    self.holder_row?.get_aggregate(self.find_id(attribute)?)
  }

  /// Calls `read` with the values of the holder that count for the weapon in its hands.
  fn read<R>(&self, read: impl FnOnce(AttributeValues<'_>) -> R) -> R {
    let gear: WeaponGear<'_> = WeaponGear {
      worn: self.worn,
      fitted_item: self.fitted_item,
    };

    read(AttributeSources::new(self.registry, &[&gear]).read(self.objects, self.holder, self.holder_row))
  }

  /// Returns the id of `attribute`, or `None` in a game that declares no attributes of firearms.
  fn find_id(&self, attribute: WeaponAttribute) -> Option<AttributeId> {
    self.registry.find(attribute.get_name())
  }
}

impl Debug for WeaponModifiers<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("WeaponModifiers")
      .field("fitted_item", &self.fitted_item)
      .field("holder", &self.holder)
      .finish_non_exhaustive()
  }
}
