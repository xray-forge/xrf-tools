//! Selection rules of a packing configuration.

use std::ffi::OsStr;

use xrf_archive::ArchiveDescriptor;
use xrf_fs::StagedFile;

use crate::archive_extension_pattern::ArchiveExtensionPattern;
use crate::pack::config::ArchivePackConfig;
use crate::pack::source::ArchivePackSkipReason;
use crate::path::{is_component_prefix, is_same_name};

impl ArchivePackConfig {
  /// Returns whether an exclusion rule covers `name`: a recursive rule covers the directory and everything below it, a
  /// plain one only the directory itself.
  ///
  /// Either separator matches, so `configs/private\` names `configs\private`.
  pub(crate) fn is_excluded_directory(&self, name: &str) -> bool {
    self.is_recursively_excluded_directory(name)
      || self
        .exclude_directories
        .iter()
        .any(|directory| !directory.is_recursive && is_same_name(name, &directory.path))
  }

  /// Returns whether a recursive exclusion rule covers `name`, so nothing below it has to be read.
  pub(crate) fn is_recursively_excluded_directory(&self, name: &str) -> bool {
    self
      .exclude_directories
      .iter()
      .any(|directory| directory.is_recursive && is_component_prefix(name, &directory.path))
  }

  /// Returns the rule that leaves a file out of the archive, or `None` when the file is packed.
  pub(crate) fn get_skip_reason(&self, name: &str) -> Option<ArchivePackSkipReason> {
    // Applies whatever the configuration says, because an unfinished file is never part of the game.
    if StagedFile::is_sibling(OsStr::new(name.rsplit('\\').next().unwrap_or(name))) {
      return Some(ArchivePackSkipReason::UnfinishedWrite);
    }

    if ArchiveExtensionPattern::is_any_matched(name, &self.exclude_extensions) {
      return Some(ArchivePackSkipReason::ExcludedExtension);
    }

    if !self.is_with_skip_list {
      return None;
    }

    let lowered: String = name.to_ascii_lowercase();
    let file: &str = lowered.rsplit('\\').next().unwrap_or(&lowered);
    let extension: &str = ArchiveExtensionPattern::extension_of(file);
    let stem: &str = &file[..file.len() - extension.len()];

    Self::is_on_skip_list(&lowered, file, stem, extension).then_some(ArchivePackSkipReason::SkipList)
  }

  /// Returns whether the built-in skip list covers a lower-case name, given its last component and that component's
  /// stem and dotted extension.
  fn is_on_skip_list(lowered: &str, file: &str, stem: &str, extension: &str) -> bool {
    if lowered.contains("textures\\lod\\") || lowered.contains("textures\\det\\") {
      return true;
    }

    // Terrain tiles are rebuilt from their masks, so only the masks are packed.
    if extension != ".thm" && lowered.contains("textures\\terrain\\terrain_") && !stem.ends_with("_mask") {
      return true;
    }

    if lowered.contains("textures\\") && stem.ends_with("_nmap") && !stem.contains("water_flowing_nmap") {
      return true;
    }

    // Level build intermediates, except the lighting the engine still reads.
    if stem == "build" {
      return matches!(extension, ".aimap" | ".cform" | ".details" | ".prj");
    }

    if stem == "do_light" && extension == ".ltx" {
      return true;
    }

    if matches!(
      extension,
      ".txt" | ".tga" | ".smf" | ".vcproj" | ".sln" | ".old" | ".rc"
    ) {
      return true;
    }

    // xrCompress lists only `.db`. The engine never mounts a volume from inside another, so every volume extension is
    // skipped.
    if ArchiveDescriptor::is_volume_path(file) {
      return true;
    }

    // Editor and backup leftovers, recognized by the character after the dot as in xrCompress.
    matches!(extension.chars().nth(1), Some('~' | '_'))
  }
}

#[cfg(test)]
mod tests {
  use crate::pack::config::{ArchivePackConfig, ArchivePackDirectory};
  use crate::pack::source::ArchivePackSkipReason;

  fn config() -> ArchivePackConfig {
    ArchivePackConfig::new("gamedata", "db", "configs")
  }

  fn is_skipped(config: &ArchivePackConfig, name: &str) -> bool {
    config.get_skip_reason(name).is_some()
  }

  fn config_excluding(path: &str, is_recursive: bool) -> ArchivePackConfig {
    let mut config: ArchivePackConfig = config();

    config.exclude_directories = vec![ArchivePackDirectory {
      path: String::from(path),
      is_recursive,
    }];

    config
  }

  #[test]
  fn skips_what_the_engine_rebuilds_or_never_reads() {
    for name in [
      "textures\\lod\\lod_wall.dds",
      "textures\\det\\det_grass.dds",
      "textures\\terrain\\terrain_swamp.dds",
      "textures\\wall_nmap.dds",
      "levels\\l01_escape\\build.cform",
      "configs\\do_light.ltx",
      "readme.txt",
      "textures\\wall.tga",
      "database\\nested.db",
      // Volumes that an earlier build wrote into the source tree.
      "db\\configs.db0",
      "db\\patch.xdb",
      "db\\patch.xdb3",
      "db\\Configs.DB1",
      "db\\patch.dbf",
      // The backup marker is the first character after the dot.
      "configs\\system.~ltx",
      "configs\\system._ltx",
    ] {
      assert!(is_skipped(&config(), name), "{name} should be skipped");
    }
  }

  #[test]
  fn keeps_what_the_engine_loads() {
    for name in [
      "configs\\system.ltx",
      "scripts\\xr_logic.script",
      "textures\\wall.dds",
      "textures\\terrain\\terrain_swamp_mask.dds",
      "textures\\terrain\\terrain_swamp.thm",
      "textures\\water\\water_flowing_nmap.dds",
      "levels\\l01_escape\\build.lights",
      "meshes\\actor.ogf",
      "configs\\system.ltx~",
      // A directory named like a volume is not one, so its files are packed.
      "levels\\old.db0\\level.ltx",
    ] {
      assert!(!is_skipped(&config(), name), "{name} should be kept");
    }
  }

  #[test]
  fn applies_configured_extension_patterns() {
    let mut config: ArchivePackConfig = config();

    config.exclude_extensions = vec![String::from("*.json")];

    assert_eq!(
      config.get_skip_reason("configs\\data.json"),
      Some(ArchivePackSkipReason::ExcludedExtension)
    );
    assert_eq!(config.get_skip_reason("configs\\data.ltx"), None);
    assert_eq!(
      config.get_skip_reason("readme.txt"),
      Some(ArchivePackSkipReason::SkipList),
      "and the built-in list is the other answer"
    );
  }

  #[test]
  fn a_recursive_exclusion_takes_the_directory_and_everything_below_it() {
    let config: ArchivePackConfig = config_excluding("configs", true);

    assert!(config.is_excluded_directory("configs"));
    assert!(config.is_excluded_directory("configs\\system.ltx"));
    assert!(config.is_excluded_directory("configs\\weapons\\w_ak74.ltx"));

    // A byte prefix would also match directories whose names only start the same.
    assert!(!config.is_excluded_directory("configs_backup"));
    assert!(!config.is_excluded_directory("configs_backup\\system.ltx"));
    assert!(!config.is_excluded_directory("configs2\\system.ltx"));
  }

  #[test]
  fn a_plain_exclusion_takes_only_the_directory_it_names() {
    let config: ArchivePackConfig = config_excluding("configs", false);

    assert!(config.is_excluded_directory("configs"));
    assert!(!config.is_excluded_directory("configs\\weapons"));
    assert!(!config.is_excluded_directory("configs_backup"));
  }

  #[test]
  fn an_exclusion_matches_the_case_the_engine_folds() {
    for is_recursive in [true, false] {
      let config: ArchivePackConfig = config_excluding("Configs", is_recursive);

      assert!(
        config.is_excluded_directory("configs"),
        "a mixed-case rule names the same directory (recursive: {is_recursive})"
      );
    }

    assert!(config_excluding("Configs", true).is_excluded_directory("CONFIGS\\system.ltx"));
  }

  #[test]
  fn an_exclusion_is_matched_however_its_separators_are_spelled() {
    for path in ["configs/weapons", "configs\\weapons\\", "configs/weapons/"] {
      let recursive: ArchivePackConfig = config_excluding(path, true);
      let shallow: ArchivePackConfig = config_excluding(path, false);

      assert!(
        recursive.is_excluded_directory("configs\\weapons\\w_ak74.ltx"),
        "'{path}'"
      );
      assert!(
        !recursive.is_excluded_directory("configs\\weapons_old\\w_ak74.ltx"),
        "'{path}'"
      );
      assert!(shallow.is_excluded_directory("configs\\weapons"), "'{path}'");
      assert!(
        !shallow.is_excluded_directory("configs\\weapons\\w_ak74.ltx"),
        "'{path}'"
      );
    }
  }

  #[test]
  fn configured_patterns_apply_without_the_built_in_list() {
    let mut config: ArchivePackConfig = config();

    config.is_with_skip_list = false;
    config.exclude_extensions = vec![String::from("*.json")];

    assert!(is_skipped(&config, "configs\\data.json"));
    assert!(!is_skipped(&config, "readme.txt"), "the built-in list is off");
  }
}
