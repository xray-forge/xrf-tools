use std::sync::Arc;
use std::time::Instant;

use xrf_character::{CharacterListedFiles, Characters};
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigSource};
use xrf_ltx::{Ltx, LtxResolution, LtxResolveRequest};
use xrf_ltx_project::LtxProject;
use xrf_vfs::XrayLogicalPath;

use crate::host::game_text_source::GameTextSource;
use crate::spawn::game_start_characters::GameStartCharacters;

/// Tree configs kept for the run: `configs\system.ltx` resolved once and other configs on request, in the tree's
/// dialect, loose or archived. Systems read them through `xrf-game-config`, and failures become issues, never silent
/// defaults.
pub struct GameConfigs {
  project: LtxProject,
  system: ConfigFile,
}

impl GameConfigs {
  /// `system.ltx` path used in issues.
  const SYSTEM_FILE: &'static str = "system.ltx";

  /// Where under `configs` a text stands while it resolves, a name no tree gives a config.
  const TEXT_FILE: &'static str = "xrf_text.ltx";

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
  pub fn get_project(&self) -> &LtxProject {
    &self.project
  }

  /// Reads NPC profiles and specific characters from the files `[profiles]` lists, as a new game's start takes them;
  /// unreadable files and repeated ids become its issues.
  pub(crate) fn read_characters(&self) -> GameStartCharacters {
    let started: Instant = Instant::now();
    let mut issues: ConfigIssues = ConfigIssues::default();
    let characters: Characters = self.read_listed_characters(&mut issues);

    GameStartCharacters {
      characters,
      issues,
      elapsed: started.elapsed(),
    }
  }

  /// Reads the characters of the files `[profiles]` lists, none where it lists none or they have no path.
  fn read_listed_characters(&self, issues: &mut ConfigIssues) -> Characters {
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

  /// Reads `text` at `TEXT_FILE`, in the tree's dialect.
  fn read_text(&self, name: &str, text: &str) -> XrfResult<ConfigFile> {
    let logical: XrayLogicalPath = self.project.config_path(Self::TEXT_FILE)?;
    let source: GameTextSource<'_, _> = GameTextSource {
      configs: self.project.document_source(),
      path: logical.as_str(),
      document: Arc::new(Ltx::read_document_from_str(text)?),
    };
    let resolution: LtxResolution =
      self
        .project
        .get_dialect()
        .resolve(logical.as_str(), &source, LtxResolveRequest::plain())?;

    Ok(ConfigFile::of_resolution(name, Arc::new(resolution)))
  }
}
