use xrf_ltx::Section;

/// Classifies `system.ltx` sections by the keys the engine reads.
pub(crate) struct GamedataItemSection;

impl GamedataItemSection {
  /// Returns whether the section is a weapon the engine creates, by its class keys and the keys only weapons have.
  pub(crate) fn is_weapon(section: &Section) -> bool {
    section.contains_key("class")
      && section.contains_key("weapon_class")
      && (section.get("$scheme").is_some_and(|it| it == "$item_weapon")
        || section.contains_key("flame_particles")
        || section.contains_key("flame"))
  }

  /// Returns whether the section is a HUD item, a model attached to the player hands. The engine requires `item_visual`
  /// in each (`attachable_hud_item::load`).
  pub(crate) fn is_hud_item(section: &Section) -> bool {
    section.contains_key("item_visual")
  }

  /// Returns whether the section describes the player hands, by their anchor keys.
  pub(crate) fn is_player_hud(section: &Section) -> bool {
    section.contains_key("visual")
      && section.contains_key("position")
      && section.contains_key("orientation")
      && section.contains_key("ancor_0")
      && section.contains_key("ancor_1")
  }

  /// Returns the motion name of an `anm_*` value: its first comma-separated token. The rest are parameters.
  pub(crate) fn get_motion_name(value: &str) -> &str {
    value.split(',').next().unwrap_or(value).trim()
  }
}

#[cfg(test)]
mod tests {
  use super::GamedataItemSection;

  #[test]
  fn names_the_motion_before_its_parameters() {
    assert_eq!(GamedataItemSection::get_motion_name("anm_shots, 1.0"), "anm_shots");
    assert_eq!(GamedataItemSection::get_motion_name(" anm_idle "), "anm_idle");
  }
}
