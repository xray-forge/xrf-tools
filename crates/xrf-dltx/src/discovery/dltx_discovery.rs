use xrf_extension::XrayExtension;

use crate::discovery::dltx_attachment::DltxAttachment;

/// Finds the files that patch a base config, in the order the engine applies them.
pub(crate) struct DltxDiscovery;

impl DltxDiscovery {
  /// Depth of the base root; its includes count up from here.
  pub(crate) const BASE_DEPTH: i32 = 0;

  /// Depth step between consecutive mod files (`Xr_ini.cpp`).
  ///
  /// Includes of a mod file count up one per level, so 200 slots keep them out of the next mod file's range.
  pub(crate) const MOD_DEPTH_STEP: i32 = -200;

  /// Prefix of a patch file's name, from the engine's `mod_<stem>_*.ltx` glob.
  pub(crate) const MOD_PREFIX: &'static str = "mod_";

  /// Returns the mod files attached to `base_name`, in the order the engine loads them.
  ///
  /// `siblings` holds every file name in the base file's directory; nothing below it is searched. A name that also fits
  /// a longer base is left to that base: with `system.ltx` and `system_foo.ltx` both present, `mod_system_foo_bar.ltx`
  /// patches only the latter.
  ///
  /// The alphabetically last file wins a conflict, because depth decreases along the list and lower depth wins
  /// (`Xr_ini.cpp`).
  pub(crate) fn attachments_of(base_name: &str, siblings: &[String]) -> Vec<DltxAttachment> {
    let Some(stem) = Self::config_stem(base_name) else {
      return Vec::new();
    };

    let ambiguous: Vec<&String> = siblings
      .iter()
      .filter(|name| Self::is_longer_base_than(name, stem))
      .collect();

    let mut matched: Vec<&String> = siblings
      .iter()
      .filter(|name| Self::is_mod_of(name, stem))
      .filter(|name| {
        !ambiguous
          .iter()
          .any(|longer| Self::belongs_to_longer_base(name, longer))
      })
      .collect();

    // Sorted by lowercase name, as the engine's `FS_FileSet` holds names `FS_Path::_update` lowercased. Sorting as
    // recorded would put `mod_System_b.ltx` before `mod_system_a.ltx` and let the wrong file win.
    matched.sort_by_cached_key(|name| name.to_ascii_lowercase());

    matched
      .into_iter()
      .zip(1_i32..)
      .map(|(name, rank)| DltxAttachment {
        depth: Self::MOD_DEPTH_STEP * rank,
        name: name.clone(),
      })
      .collect()
  }

  /// Returns whether `name` is `mod_<stem>_*.ltx`.
  ///
  /// The engine's `*` may match nothing, so `mod_system_.ltx` patches `system.ltx` (`LocatorAPI_defs.cpp:117-140`).
  fn is_mod_of(name: &str, stem: &str) -> bool {
    Self::strip_prefix_folded(name, Self::MOD_PREFIX)
      .and_then(|rest| Self::strip_prefix_folded(rest, stem))
      .and_then(|rest| rest.strip_prefix('_'))
      .is_some_and(|rest| XrayExtension::Ltx.matches(rest))
  }

  /// Returns whether `name` is another base config whose stem extends `stem` after a `_`, so mod names may fit both.
  ///
  /// At least one character must follow the separator, so `system_.ltx` does not count.
  fn is_longer_base_than(name: &str, stem: &str) -> bool {
    Self::config_stem(name)
      .and_then(|other| Self::strip_prefix_folded(other, stem))
      .and_then(|rest| rest.strip_prefix('_'))
      .is_some_and(|rest| !rest.is_empty())
  }

  /// Returns whether `name` is a mod file of `longer_base` rather than of the shorter stem being resolved.
  ///
  /// The engine tests `mod_<longer stem>_.+\.ltx`, which needs at least one character for `.+`.
  fn belongs_to_longer_base(name: &str, longer_base: &str) -> bool {
    let Some(longer_stem) = Self::config_stem(longer_base) else {
      return false;
    };

    Self::strip_prefix_folded(name, Self::MOD_PREFIX)
      .and_then(|rest| Self::strip_prefix_folded(rest, longer_stem))
      .and_then(|rest| rest.strip_prefix('_'))
      .and_then(Self::config_stem)
      .is_some_and(|rest| !rest.is_empty())
  }

  /// Returns `value` without `prefix`, compared without ASCII case; a Cyrillic name compares as written.
  fn strip_prefix_folded<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    value
      .get(..prefix.len())
      .filter(|start| start.eq_ignore_ascii_case(prefix))
      .map(|_| &value[prefix.len()..])
  }

  /// Returns a config's name without its extension, or `None` when the name is not a config.
  fn config_stem(name: &str) -> Option<&str> {
    if !XrayExtension::Ltx.matches(name) {
      return None;
    }

    name.rsplit_once('.').map(|(stem, _)| stem)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn names(of: &str, siblings: &[&str]) -> Vec<String> {
    DltxDiscovery::attachments_of(
      of,
      &siblings.iter().map(|it| String::from(*it)).collect::<Vec<String>>(),
    )
    .into_iter()
    .map(|attachment| attachment.name)
    .collect()
  }

  #[test]
  fn matches_mod_files_of_the_base_stem() {
    assert_eq!(
      names(
        "system.ltx",
        &["system.ltx", "mod_system_a.ltx", "mod_system_b.ltx", "other.ltx"]
      ),
      vec!["mod_system_a.ltx", "mod_system_b.ltx"]
    );
  }

  #[test]
  fn orders_matches_ascending_so_the_last_one_wins() {
    let attachments: Vec<DltxAttachment> = DltxDiscovery::attachments_of(
      "system.ltx",
      &["mod_system_zzz.ltx", "mod_system_aaa.ltx"]
        .iter()
        .map(|it| String::from(*it))
        .collect::<Vec<String>>(),
    );

    assert_eq!(attachments[0].name, "mod_system_aaa.ltx");
    assert_eq!(attachments[0].depth, -200);
    assert_eq!(attachments[1].name, "mod_system_zzz.ltx");
    assert_eq!(attachments[1].depth, -400);

    // Lower depth wins, so the alphabetically last file outranks the first.
    assert!(attachments[1].depth < attachments[0].depth);
  }

  #[test]
  fn an_empty_suffix_still_matches() {
    // The engine's `*` may match nothing.
    assert_eq!(names("system.ltx", &["mod_system_.ltx"]), vec!["mod_system_.ltx"]);
  }

  #[test]
  fn a_mod_file_of_a_longer_base_is_left_to_that_base() {
    // Both bases fit `mod_system_foo_bar.ltx`, and the longer one claims it.
    let siblings: &[&str] = &[
      "system.ltx",
      "system_foo.ltx",
      "mod_system_bar.ltx",
      "mod_system_foo_bar.ltx",
    ];

    assert_eq!(names("system.ltx", siblings), vec!["mod_system_bar.ltx"]);
    assert_eq!(names("system_foo.ltx", siblings), vec!["mod_system_foo_bar.ltx"]);
  }

  #[test]
  fn ambiguity_needs_the_longer_base_to_exist() {
    // Without `system_foo.ltx`, the shorter base keeps the file.
    assert_eq!(
      names("system.ltx", &["system.ltx", "mod_system_foo_bar.ltx"]),
      vec!["mod_system_foo_bar.ltx"]
    );
  }

  #[test]
  fn a_base_named_with_a_trailing_separator_does_not_create_ambiguity() {
    // `system_.ltx` has nothing after the separator, so the engine's `.+` does not match it.
    assert_eq!(
      names("system.ltx", &["system.ltx", "system_.ltx", "mod_system_a.ltx"]),
      vec!["mod_system_a.ltx"]
    );
  }

  #[test]
  fn ignores_files_that_are_not_mods_of_this_base() {
    assert_eq!(
      names(
        "system.ltx",
        &["mod_other_a.ltx", "mod_systema.ltx", "mod_system_a.xml", "system.ltx"]
      ),
      Vec::<String>::new()
    );
  }

  #[test]
  fn a_base_without_the_ltx_extension_has_no_attachments() {
    assert_eq!(names("system", &["mod_system_a.ltx"]), Vec::<String>::new());
  }

  #[test]
  fn attaches_a_mod_file_whose_case_does_not_match_the_base() {
    // The engine compares lowercased names, while a listing keeps the case a mod author typed.
    assert_eq!(
      names(
        "System.LTX",
        &["System.LTX", "mod_SYSTEM_a.ltx", "MOD_system_b.Ltx", "mod_other_c.ltx"]
      ),
      vec!["mod_SYSTEM_a.ltx", "MOD_system_b.Ltx"]
    );
  }

  #[test]
  fn orders_folded_so_the_alphabetically_last_file_wins_whatever_case_it_is_in() {
    // Byte order would put upper-case names first and let `mod_System_A.ltx` win; in the engine's folded order `b`
    // outranks `A`.
    let attachments: Vec<DltxAttachment> = DltxDiscovery::attachments_of(
      "system.ltx",
      &["mod_system_b.ltx", "mod_System_A.ltx"]
        .iter()
        .map(|it| String::from(*it))
        .collect::<Vec<String>>(),
    );

    assert_eq!(attachments[0].name, "mod_System_A.ltx");
    assert_eq!(attachments[1].name, "mod_system_b.ltx");
    assert!(attachments[1].depth < attachments[0].depth);
  }

  #[test]
  fn resolves_ambiguity_whatever_case_the_longer_base_was_recorded_in() {
    // The rule for longer bases ignores case too, or both configs would load the file.
    let siblings: &[&str] = &[
      "system.ltx",
      "System_Foo.LTX",
      "mod_system_bar.ltx",
      "mod_SYSTEM_foo_bar.ltx",
    ];

    assert_eq!(names("system.ltx", siblings), vec!["mod_system_bar.ltx"]);
    assert_eq!(names("System_Foo.LTX", siblings), vec!["mod_SYSTEM_foo_bar.ltx"]);
  }

  #[test]
  fn a_name_merely_ending_in_the_letters_is_not_a_config() {
    // `systemxltx` has no dot, so it is not a config.
    assert_eq!(names("systemxltx", &["mod_systemxltx_a.ltx"]), Vec::<String>::new());
    assert_eq!(names("system.ltx", &["mod_system_altx"]), Vec::<String>::new());
  }
}
