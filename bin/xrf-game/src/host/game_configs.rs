use std::sync::Arc;

use xrf_character::{CharacterListedFiles, Characters};
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeSettings;
use xrf_game_ballistics::BallisticsConfig;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigSource};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_movement::WalkMode;
use xrf_game_sound::MaterialSoundsConfig;
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};
use xrf_ltx::{Ltx, LtxResolution, LtxResolveRequest};
use xrf_ltx_project::LtxProject;
use xrf_vfs::XrayLogicalPath;

use crate::host::game_alife_config::GameAlifeConfig;
use crate::host::game_player_config::GamePlayerConfig;
use crate::host::game_user_data_source::GameUserDataSource;
use crate::time::game_clock::GameClock;

/// Tree configs kept for the run: `configs\system.ltx` resolved once and other configs on request, in the tree's
/// dialect, loose or archived. Systems read them through `xrf-game-config`, and failures become issues, never silent
/// defaults.
pub struct GameConfigs {
  project: LtxProject,
  system: ConfigFile,
}

impl GameConfigs {
  /// Config holding `[alife]`.
  const ALIFE_FILE: &'static str = "alife.ltx";

  /// `system.ltx` path used in issues.
  const SYSTEM_FILE: &'static str = "system.ltx";

  /// Where under `configs` a visual's user data stands while it resolves, a name no tree gives a config.
  const USER_DATA_FILE: &'static str = "xrf_visual_user_data.ltx";

  /// Directory under `configs` naming listed character files.
  const CHARACTERS_PREFIX: &'static str = "gameplay";

  /// Opens the configs of `project`, resolving `system.ltx`.
  ///
  /// # Errors
  ///
  /// Returns an error when `system.ltx` does not resolve.
  pub fn open(project: LtxProject) -> XrfResult<Self> {
    let system: ConfigFile = ConfigFile::of_resolution(Self::SYSTEM_FILE, project.system_ltx()?);

    Ok(Self { project, system })
  }

  /// Returns the project the configs resolve in, for reads past `ConfigSource`'s files: the controls and a new game's
  /// releases.
  pub(crate) fn get_project(&self) -> &LtxProject {
    &self.project
  }

  /// Reads `[alife]` with mod overrides applied: A-Life settings and game clock, using Call of Pripyat values for
  /// failures, each an issue in `issues`.
  pub(crate) fn read_alife(&self, issues: &mut ConfigIssues) -> GameAlifeConfig {
    let defaults: GameAlifeConfig = GameAlifeConfig {
      settings: AlifeSettings::default(),
      clock: GameClock::default(),
    };
    let file: ConfigFile = match self.read_file(Self::ALIFE_FILE) {
      Ok(file) => file,
      Err(error) => {
        issues.push_file(
          Self::ALIFE_FILE,
          format!("does not read, A-Life runs on Call of Pripyat's: {error}"),
        );

        return defaults;
      }
    };

    file
      .require_section(AlifeSettings::SECTION, issues)
      .map_or(defaults, |mut section| GameAlifeConfig {
        settings: AlifeSettings::read(&mut section),
        clock: GameClock::read(&mut section),
      })
  }

  /// Reads death loot's rules from `managers\drop_manager.ltx`; a tree without it keeps every dead stalker's inventory
  /// as it was and drops nothing, said as an issue in `issues`, as is each mistyped line.
  pub(crate) fn read_death_loot(&self, issues: &mut ConfigIssues) -> DeathLootConfig {
    match self.read_file(DeathLootConfig::FILE) {
      Ok(file) => DeathLootConfig::read(&file, issues),
      Err(error) => {
        issues.push_file(
          DeathLootConfig::FILE,
          format!("does not read, so the dead keep what they held and drop nothing: {error}"),
        );

        DeathLootConfig::default()
      }
    }
  }

  /// Reads body release's rules from `managers\release_body_manager.ltx`; a tree without it keeps xrf-engine's
  /// defaults, said as an issue in `issues`, as is each mistyped key.
  pub(crate) fn read_body_release(&self, issues: &mut ConfigIssues) -> BodyReleaseConfig {
    match self.read_file(BodyReleaseConfig::FILE) {
      Ok(file) => BodyReleaseConfig::read(&file, issues),
      Err(error) => {
        issues.push_file(
          BodyReleaseConfig::FILE,
          format!("does not read, so corpses go by xrf-engine's defaults: {error}"),
        );

        BodyReleaseConfig::default()
      }
    }
  }

  /// Reads player settings from `system.ltx`: walking from `[actor]`, stamina and metabolism from the section its
  /// `condition_sect` names (`[actor]` itself where unset, as `LoadCondition` reads it).
  pub(crate) fn read_player_config(&self, issues: &mut ConfigIssues) -> GamePlayerConfig {
    let (walk, condition): (WalkMode, String) = self
      .system
      .require_section(WalkMode::ACTOR_SECTION, issues)
      .map_or_else(
        || (WalkMode::default(), String::from(WalkMode::ACTOR_SECTION)),
        |mut section| {
          let condition: String = section.read_or(
            StaminaConfig::CONDITION_SECTION_KEY,
            String::from(WalkMode::ACTOR_SECTION),
          );

          (WalkMode::read(&mut section), condition)
        },
      );
    let (stamina, metabolism): (StaminaConfig, MetabolismConfig) = self
      .system
      .require_section(&condition, issues)
      .map_or_else(Default::default, |mut section| {
        (StaminaConfig::read(&mut section), MetabolismConfig::read(&mut section))
      });

    GamePlayerConfig {
      walk,
      stamina,
      metabolism,
    }
  }

  /// Reads the collide sound volumes from `system.ltx` `[sound]`, Anomaly's where it fails, each failure an issue.
  pub(crate) fn read_material_sounds(&self, issues: &mut ConfigIssues) -> MaterialSoundsConfig {
    self
      .system
      .require_section(MaterialSoundsConfig::SECTION, issues)
      .map_or_else(MaterialSoundsConfig::default, |mut section| {
        MaterialSoundsConfig::read(&mut section)
      })
  }

  /// Reads what bullets fly by from `[bullet_manager]`, Anomaly's where it fails, each failure an issue.
  pub(crate) fn read_ballistics(&self, issues: &mut ConfigIssues) -> BallisticsConfig {
    self
      .system
      .require_section(BallisticsConfig::SECTION, issues)
      .map_or_else(BallisticsConfig::default, |mut section| {
        BallisticsConfig::read(&mut section)
      })
  }

  /// Reads NPC profiles and specific characters from the files `[profiles]` lists; unreadable files and repeated ids
  /// become issues in `issues`.
  pub(crate) fn read_characters(&self, issues: &mut ConfigIssues) -> Characters {
    let mut characters: Characters = Characters::default();
    let Some(files) = CharacterListedFiles::from_system_ltx(self.system.get_ltx()) else {
      issues.push_file(
        Self::SYSTEM_FILE,
        "lists no character files under [profiles]; no NPC is given a specific character",
      );

      return characters;
    };
    let prefix: XrayLogicalPath = match self.project.config_path(Self::CHARACTERS_PREFIX) {
      Ok(prefix) => prefix,
      Err(error) => {
        issues.push_file(Self::SYSTEM_FILE, format!("character files have no path: {error}"));

        return characters;
      }
    };

    for finding in characters.read_listed(self.project.search(), prefix.as_str(), &files) {
      issues.push_file(&finding.logical_path, finding.message);
    }

    characters
  }

  /// Reads the user data `text` of visual `visual` as `CInifile` reads `LL_UserData`, against the config directory: its
  /// includes resolve as a config's of `configs` do, in the tree's dialect.
  ///
  /// # Errors
  ///
  /// Returns an error when the text does not parse or an include does not resolve.
  pub(crate) fn read_user_data(&self, (visual, text): (&str, &str)) -> XrfResult<ConfigFile> {
    let logical: XrayLogicalPath = self.project.config_path(Self::USER_DATA_FILE)?;
    let source: GameUserDataSource<'_, _> = GameUserDataSource {
      configs: self.project.document_source(),
      path: logical.as_str(),
      document: Arc::new(Ltx::read_document_from_str(text)?),
    };
    let resolution: LtxResolution =
      self
        .project
        .get_dialect()
        .resolve(logical.as_str(), &source, LtxResolveRequest::plain())?;

    Ok(ConfigFile::of_resolution(visual, Arc::new(resolution)))
  }
}

impl ConfigSource for GameConfigs {
  fn get_system(&self) -> &ConfigFile {
    &self.system
  }

  /// Reads the config at `path`, refusing a missing one, which would otherwise resolve as empty.
  fn read_file(&self, path: &str) -> XrfResult<ConfigFile> {
    let logical: XrayLogicalPath = self.project.config_path(path)?;

    if self.project.search().find(logical.as_str())?.is_none() {
      return Err(XrfError::not_found(format!("the tree holds no {}", logical.as_str())));
    }

    Ok(ConfigFile::of_resolution(path, self.project.read_resolution(&logical)?))
  }
}
