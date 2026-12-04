use xrf_game_config::ConfigReader;
use xrf_math::glam::Vec3;

/// Where a weapon's hud section stands the hands before the eye and the weapon on the hands, and how far aiming moves
/// them, as `hud_item_measures::load` reads it for a widescreen view: each key's `_16x9` line where there is one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponHudPlacement {
  /// The hands from the eye: position in metres, and heading, pitch and bank in degrees (`hands_position`,
  /// `hands_orientation`).
  pub hands_position: Vec3,
  pub hands_orientation: Vec3,
  /// The weapon from the hands' anchor bone, likewise (`item_position`, `item_orientation`).
  pub item_position: Vec3,
  pub item_orientation: Vec3,
  /// Which of the hands' anchor bones the weapon hangs from (`attach_place_idx`).
  pub anchor: u16,
  /// The hands moved at rest and while aiming: position in metres, and turns about `x`, `y` and `z` in radians
  /// (`base_hud_offset_pos` and `_rot`, none by default; `aim_hud_offset_pos` and `_rot`).
  pub rest_offset: (Vec3, Vec3),
  pub aim_offset: (Vec3, Vec3),
}

impl WeaponHudPlacement {
  const WIDESCREEN_SUFFIX: &'static str = "_16x9";

  /// Reads a hud section's placement; keys X-Ray reads unconditionally are issues when missing and stand at nothing.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      hands_position: Self::read_widescreen(section, "hands_position", true),
      hands_orientation: Self::read_widescreen(section, "hands_orientation", true),
      item_position: section.require_or("item_position", Vec3::ZERO),
      item_orientation: section.require_or("item_orientation", Vec3::ZERO),
      anchor: u16::try_from(section.require_or::<u32>("attach_place_idx", 0)).unwrap_or(0),
      rest_offset: (
        Self::read_widescreen(section, "base_hud_offset_pos", false),
        Self::read_widescreen(section, "base_hud_offset_rot", false),
      ),
      aim_offset: (
        Self::read_widescreen(section, "aim_hud_offset_pos", true),
        Self::read_widescreen(section, "aim_hud_offset_rot", true),
      ),
    }
  }

  /// The `_16x9` line of `key`, else `key` itself; nothing without either, an issue when `is_required`.
  fn read_widescreen(section: &mut ConfigReader<'_, '_>, key: &str, is_required: bool) -> Vec3 {
    let widescreen: String = format!("{key}{}", Self::WIDESCREEN_SUFFIX);

    if section.has(&widescreen) {
      section.read_or(&widescreen, Vec3::ZERO)
    } else if is_required {
      section.require_or(key, Vec3::ZERO)
    } else {
      section.read_or(key, Vec3::ZERO)
    }
  }
}
