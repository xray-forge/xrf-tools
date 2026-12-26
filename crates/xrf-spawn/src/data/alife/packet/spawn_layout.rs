use std::fmt::Debug;
use std::ops::RangeInclusive;

use xrf_error::{XrfError, XrfResult};

use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
use crate::data::alife::script_dialect::ScriptDialect;

/// Fields an object's packets carry, selected by the spawn version and script version of the spawn packet header.
///
/// The engine gates class fields on the spawn version (`m_wVersion`); scripts gate their own on the script version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SpawnLayout {
  pub(crate) version: u16,
  pub(crate) script_version: u16,
}

impl SpawnLayout {
  /// Spawn version of Shadow of Chernobyl (`xrServer_Objects.h` of its engine), which is not supported.
  pub(crate) const SHADOW_OF_CHERNOBYL_VERSION: u16 = 118;

  /// Spawn versions found in Clear Sky's levels; its release writes 124 (`xrServer_Objects.h` of its engine).
  ///
  /// Below 122 an item's update packet and a smart cover's spawn fields have another layout
  /// (`CSE_ALifeInventoryItem::UPDATE_Read`, `CSE_SmartCover::STATE_Read`), which no shipped object uses.
  pub(crate) const CLEAR_SKY_VERSIONS: RangeInclusive<u16> = 122..=124;

  /// Spawn version of Call of Pripyat and its mods (`xrServer_Objects.h`).
  pub(crate) const CALL_OF_PRIPYAT_VERSION: u16 = 128;

  /// First spawn version with a smart cover's `can_fire` (`CSE_SmartCover::STATE_Read`).
  pub(crate) const SMART_COVER_FIRE_FLAG_VERSION: u16 = 128;

  /// First script version with a smart cover's last description and loopholes (`STATE_Read` of
  /// `se_smart_cover.script`).
  pub(crate) const SMART_COVER_LOOPHOLES_SCRIPT_VERSION: u16 = 9;

  /// First spawn version with an inventory box's access fields and tip (`CSE_ALifeInventoryBox::STATE_Read`).
  pub(crate) const INVENTORY_BOX_ACCESS_VERSION: u16 = 125;

  /// First spawn version with a climbable object's game material (`CSE_ALifeObjectClimable::STATE_Read`).
  pub(crate) const CLIMABLE_MATERIAL_VERSION: u16 = 127;

  /// First spawn version with an inventory item's installed upgrades (`CSE_ALifeInventoryItem::STATE_Read`).
  pub(crate) const ITEM_UPGRADES_VERSION: u16 = 124;

  /// First spawn version with a weapon's loaded launcher grenades (`CSE_ALifeItemWeapon::STATE_Read`).
  pub(crate) const WEAPON_GRENADES_VERSION: u16 = 123;

  /// First spawn version with a trader's corpse access fields (`CSE_ALifeTraderAbstract::STATE_Read`).
  pub(crate) const TRADER_CORPSE_ACCESS_VERSION: u16 = 125;

  /// Script version Clear Sky's script classes write (`current_server_entity_version` in its `system.ltx`). The scripts
  /// read fewer fields below it, but no shipped object does that, so other versions are refused.
  pub(crate) const CLEAR_SKY_SCRIPT_VERSION: u16 = 8;

  /// Returns whether objects of spawn `version` can be read and written: Clear Sky's and Call of Pripyat's versions.
  pub(crate) fn is_supported_version(version: u16) -> bool {
    Self::CLEAR_SKY_VERSIONS.contains(&version) || version == Self::CALL_OF_PRIPYAT_VERSION
  }

  /// Returns the game whose script classes the object follows, by its spawn version.
  pub(crate) fn script_dialect(self) -> ScriptDialect {
    if Self::CLEAR_SKY_VERSIONS.contains(&self.version) {
      ScriptDialect::ClearSky
    } else {
      ScriptDialect::CallOfPripyat
    }
  }

  /// Refuses Clear Sky script fields at any script version but [`Self::CLEAR_SKY_SCRIPT_VERSION`].
  ///
  /// # Errors
  ///
  /// Returns an error naming `owner` when the script version differs.
  pub(crate) fn ensure_clear_sky_script_version(self, owner: &str) -> XrfResult {
    if self.script_version == Self::CLEAR_SKY_SCRIPT_VERSION {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "{owner} of script version {} is not read: Clear Sky's scripts write version {}",
      self.script_version,
      Self::CLEAR_SKY_SCRIPT_VERSION
    )))
  }

  /// Returns whether a smart cover stores its `can_fire` flag.
  pub(crate) fn has_smart_cover_fire_flag(self) -> bool {
    self.version >= Self::SMART_COVER_FIRE_FLAG_VERSION
  }

  /// Returns whether a script smart cover stores its last description and loopholes.
  pub(crate) fn has_smart_cover_loopholes(self) -> bool {
    self.script_version >= Self::SMART_COVER_LOOPHOLES_SCRIPT_VERSION
  }

  /// Returns whether an inventory box stores its access fields and tip.
  pub(crate) fn has_inventory_box_access(self) -> bool {
    self.version >= Self::INVENTORY_BOX_ACCESS_VERSION
  }

  /// Returns whether a climbable object stores its game material.
  pub(crate) fn has_climable_material(self) -> bool {
    self.version >= Self::CLIMABLE_MATERIAL_VERSION
  }

  /// Returns whether an inventory item stores its installed upgrades.
  pub(crate) fn has_item_upgrades(self) -> bool {
    self.version >= Self::ITEM_UPGRADES_VERSION
  }

  /// Returns whether a weapon stores its loaded grenades.
  pub(crate) fn has_weapon_grenades(self) -> bool {
    self.version >= Self::WEAPON_GRENADES_VERSION
  }

  /// Returns whether a trader stores its corpse's access fields.
  pub(crate) fn has_trader_corpse_access(self) -> bool {
    self.version >= Self::TRADER_CORPSE_ACCESS_VERSION
  }

  /// Checks that a field the layout lacks holds `default`, the engine's value for it, so that a write never drops data.
  ///
  /// # Errors
  ///
  /// Returns an error when `value` differs from `default`.
  pub(crate) fn ensure_absent_default<V: Debug + PartialEq>(self, field: &str, value: &V, default: &V) -> XrfResult {
    if value == default {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "Field '{field}' holds {value:?}, which spawn version {} and script version {} have no place for: the engine \
       reads {default:?} there",
      self.version, self.script_version
    )))
  }
}

#[cfg(test)]
impl SpawnLayout {
  /// Layout of Call of Pripyat's packets, at its spawn version and script version 12.
  pub(crate) const CALL_OF_PRIPYAT: Self = Self {
    version: Self::CALL_OF_PRIPYAT_VERSION,
    script_version: 12,
  };

  /// Layout of Clear Sky's release packets, at its spawn version and script version.
  pub(crate) const CLEAR_SKY: Self = Self {
    version: 124,
    script_version: Self::CLEAR_SKY_SCRIPT_VERSION,
  };
}

impl From<&SpawnPacketHeader> for SpawnLayout {
  fn from(header: &SpawnPacketHeader) -> Self {
    Self {
      version: header.version,
      script_version: header.script_version,
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::alife::script_dialect::ScriptDialect;

  #[test]
  fn supports_clear_sky_and_call_of_pripyat_versions_only() {
    let supported: Vec<u16> = (0..=u16::from(u8::MAX))
      .filter(|version| SpawnLayout::is_supported_version(*version))
      .collect();

    assert_eq!(supported, vec![122, 123, 124, 128]);
  }

  #[test]
  fn gates_each_field_at_its_first_version() {
    let layout = |version: u16, script_version: u16| SpawnLayout {
      version,
      script_version,
    };

    assert!(!layout(124, 12).has_smart_cover_fire_flag());
    assert!(layout(128, 12).has_smart_cover_fire_flag());
    assert!(!layout(128, 8).has_smart_cover_loopholes());
    assert!(layout(128, 9).has_smart_cover_loopholes());
    assert!(!layout(124, 12).has_inventory_box_access());
    assert!(layout(128, 8).has_inventory_box_access());
    assert!(!layout(124, 8).has_climable_material());
    assert!(layout(128, 12).has_climable_material());
    assert!(!layout(123, 8).has_item_upgrades());
    assert!(layout(124, 8).has_item_upgrades());
    assert!(!layout(122, 8).has_weapon_grenades());
    assert!(layout(123, 8).has_weapon_grenades());
    assert!(!layout(124, 8).has_trader_corpse_access());
    assert!(layout(128, 12).has_trader_corpse_access());
  }

  #[test]
  fn picks_the_dialect_by_spawn_version() {
    for version in [122, 123, 124] {
      assert_eq!(
        SpawnLayout {
          version,
          script_version: 8
        }
        .script_dialect(),
        ScriptDialect::ClearSky,
        "{version}"
      );
    }

    // A Call of Pripyat packet at Clear Sky's script version stays Call of Pripyat's.
    assert_eq!(
      SpawnLayout {
        version: 128,
        script_version: 8
      }
      .script_dialect(),
      ScriptDialect::CallOfPripyat
    );
  }

  #[test]
  fn refuses_clear_sky_script_fields_of_another_script_version() {
    assert!(
      SpawnLayout::CLEAR_SKY
        .ensure_clear_sky_script_version("se_monster")
        .is_ok()
    );

    for script_version in [7, 9] {
      let layout: SpawnLayout = SpawnLayout {
        version: 123,
        script_version,
      };

      assert_eq!(
        layout
          .ensure_clear_sky_script_version("se_monster")
          .expect_err("another script version")
          .to_string(),
        format!(
          "Invalid error: se_monster of script version {script_version} is not read: Clear Sky's scripts write \
           version 8"
        )
      );
    }
  }

  #[test]
  fn refuses_a_value_an_absent_field_cannot_hold() {
    let layout: SpawnLayout = SpawnLayout {
      version: 124,
      script_version: 8,
    };

    assert!(layout.ensure_absent_default("can_fire", &1u8, &1u8).is_ok());
    assert_eq!(
      layout
        .ensure_absent_default("can_fire", &0u8, &1u8)
        .expect_err("a value other than the engine's default")
        .to_string(),
      "Invalid error: Field 'can_fire' holds 0, which spawn version 124 and script version 8 have no place for: the \
       engine reads 1 there"
    );
  }
}
