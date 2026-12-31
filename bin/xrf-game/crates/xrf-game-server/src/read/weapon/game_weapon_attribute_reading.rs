use xrf_game_attributes::{AttributeAggregate, AttributeRegistry, SourcedModifier};
use xrf_game_objects::ObjectRegistry;
use xrf_game_weapons::{WeaponAttribute, WeaponConfig, WeaponModifiers};

use crate::read::inspect::game_inspect_modifier::GameInspectModifier;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Attribute of the drawn weapon, with what makes it differ from its definition. Angles are in degrees.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameWeaponAttributeReading {
  pub(crate) name: &'static str,
  /// Value of the definition, and the value now.
  pub(crate) base: f32,
  pub(crate) current: f32,
  /// Items that modify it, each with its modifier, those fitted in the weapon first.
  pub(crate) modifiers: Vec<(GameInspectRelative, GameInspectModifier)>,
  /// Sum and factor of the holder's timed effects; `None` without any.
  pub(crate) timed: Option<(f32, f32)>,
}

impl GameWeaponAttributeReading {
  /// Reads every attribute that the weapon of `config` has, with the recoil of aiming where `is_aiming`.
  pub(crate) fn list(modifiers: &WeaponModifiers<'_>, config: &WeaponConfig, is_aiming: bool) -> Vec<Self> {
    let objects: &ObjectRegistry = modifiers.objects;
    let registry: &AttributeRegistry = modifiers.registry;

    WeaponAttribute::list_of(config)
      .iter()
      .map(|&attribute| {
        let show = |value: f32| {
          if attribute.is_angle() {
            value.to_degrees()
          } else {
            value
          }
        };
        let [current]: [f32; 1] = modifiers.get_current([attribute], config, is_aiming);

        Self {
          name: attribute.get_name(),
          base: show(attribute.get_base(config, is_aiming)),
          current: show(current),
          modifiers: modifiers
            .list_sourced(attribute)
            .iter()
            .filter_map(|sourced: &SourcedModifier| {
              Some((
                GameInspectRelative::find(objects, sourced.source)?,
                GameInspectModifier::of(&sourced.modifier, registry)?,
              ))
            })
            .collect(),
          timed: modifiers
            .get_timed(attribute)
            .map(|timed: &AttributeAggregate| (timed.add, timed.multiply)),
        }
      })
      .collect()
  }

  /// Describes the attribute, with its base and each modifier where it has any.
  pub(crate) fn describe(&self) -> String {
    let sources: Vec<String> = self
      .modifiers
      .iter()
      .map(|(item, modifier)| format!("{} of {} {}", modifier.describe_change(), item.id, item.name))
      .chain(
        self
          .timed
          .map(|(add, multiply)| format!("{add:+} ×{multiply} of timed effects")),
      )
      .collect();

    if sources.is_empty() {
      format!("{} {:.3}", self.name, self.current)
    } else {
      format!(
        "{} {:.3}, from {:.3} by {}",
        self.name,
        self.current,
        self.base,
        sources.join(", ")
      )
    }
  }
}
