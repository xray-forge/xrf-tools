use xrf_collections::OrderedMap;
use xrf_dialog::DialogListedFiles;
use xrf_ltx::Ltx;

/// Settings the dialogs check takes from `system.ltx`: the dialog and partner files the engine loads, and the profiles
/// of spawned NPCs.
pub(crate) struct DialogSystemConfig {
  /// Files the engine loads, or `None` when `system.ltx` lists none, as in a mod with only part of a game. A missing
  /// list is empty, as in the engine.
  pub(crate) listed: Option<DialogListedFiles>,
  /// First section naming each profile as its `character_profile`, by profile.
  pub(crate) profile_sections: OrderedMap<String, String>,
}

impl DialogSystemConfig {
  /// Key of an NPC's profile, read by `CSE_ALifeTraderAbstract`.
  const CHARACTER_PROFILE_KEY: &'static str = "character_profile";

  pub(crate) fn read(ltx: &Ltx) -> Self {
    let mut profile_sections: OrderedMap<String, String> = OrderedMap::default();

    for (name, section) in ltx {
      if let Some(profile) = section
        .get(Self::CHARACTER_PROFILE_KEY)
        .map(str::trim)
        .filter(|profile| !profile.is_empty())
      {
        profile_sections
          .entry(profile.to_owned())
          .or_insert_with(|| name.to_owned());
      }
    }

    Self {
      listed: DialogListedFiles::from_system_ltx(ltx),
      profile_sections,
    }
  }
}
