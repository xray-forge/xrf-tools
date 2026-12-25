use xrf_game_config::SectionNames;
use xrf_game_definition::Definition;
use xrf_math::Vector2d;
use xrf_weapon::{WEAPON_ADDON_KINDS, WeaponAddon, WeaponAddonKind, WeaponAddonSlot, WeaponAddons};

use crate::definition::weapon_addon_slot_definition::WeaponAddonSlotDefinition;

/// The addons a weapon takes.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct WeaponAddonsDefinition {
  /// Its place for a scope.
  pub scope: WeaponAddonSlotDefinition,
  /// Its place for a silencer.
  pub silencer: WeaponAddonSlotDefinition,
  /// Its place for a grenade launcher under the barrel.
  pub grenade_launcher: WeaponAddonSlotDefinition,
  /// Whether a scope draws as a model of its own, rather than as a part of the weapon's.
  #[field(default = false)]
  pub is_scope_own_model: bool,
}

impl WeaponAddonsDefinition {
  pub const fn get_slot(&self, kind: WeaponAddonKind) -> &WeaponAddonSlotDefinition {
    match kind {
      WeaponAddonKind::Scope => &self.scope,
      WeaponAddonKind::Silencer => &self.silencer,
      WeaponAddonKind::GrenadeLauncher => &self.grenade_launcher,
    }
  }

  /// Returns the addons as the weapon is dressed by them, each item under the section `sections` says it is for.
  pub fn to_addons(&self, sections: &SectionNames) -> WeaponAddons {
    WeaponAddons {
      slots: WEAPON_ADDON_KINDS
        .iter()
        .map(|entry| {
          let slot: &WeaponAddonSlotDefinition = self.get_slot(entry.kind);
          let addons: Vec<WeaponAddon> = slot
            .fits
            .iter()
            .map(|fit| WeaponAddon {
              section: String::from(sections.get_section(fit.item.get_name())),
              offset: Vector2d::new(fit.picture_x, fit.picture_y),
            })
            .collect();

          WeaponAddonSlot::new(entry, slot.get_status(), addons, self.is_scope_own_model)
        })
        .collect(),
    }
  }
}
