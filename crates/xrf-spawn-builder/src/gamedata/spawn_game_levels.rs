use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, Section};
use xrf_math::Vector3d;

use crate::gamedata::spawn_game_level::SpawnGameLevel;
use crate::gamedata::spawn_skipped_game_level::SpawnSkippedGameLevel;

/// Levels listed by `configs/game_levels.ltx` in `[levels]` order, with the skipped entries. Like xrAI's `read_levels`,
/// an entry is skipped when its section is missing or lacks a name, id or offset.
///
/// An id above 255 is skipped too, where xrAI truncates it to a byte: vanilla's test level of id 10,000 becomes 16. A
/// skipped level is an error only when requested.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpawnGameLevels {
  pub(crate) levels: Vec<SpawnGameLevel>,
  pub(crate) skipped: Vec<SpawnSkippedGameLevel>,
}

impl SpawnGameLevels {
  /// Path of the list in a gamedata root.
  pub(crate) const PATH: &'static str = "configs/game_levels.ltx";
  /// Section that lists the levels' sections.
  const LEVELS_SECTION: &'static str = "levels";

  /// Reads the list from a `game_levels.ltx`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it is not valid LTX or [`Self::from_ltx`] refuses it.
  pub(crate) fn read_from_path(path: &Path) -> XrfResult<Self> {
    Ltx::read_from_path(path)
      .and_then(|ltx| Self::from_ltx(&ltx))
      .map_err(|error| XrfError::invalid(format!("The level list {}: {error}", path.display())))
  }

  /// Reads the levels of `[levels]`, each from its own section. Names are lowercased, as in xrAI.
  ///
  /// # Errors
  ///
  /// Returns an error when `[levels]` is missing.
  pub(crate) fn from_ltx(ltx: &Ltx) -> XrfResult<Self> {
    let list: &Section = ltx
      .section(Self::LEVELS_SECTION)
      .ok_or_else(|| XrfError::invalid(format!("The level list has no [{}] section", Self::LEVELS_SECTION)))?;
    let mut levels: Self = Self {
      levels: Vec::new(),
      skipped: Vec::new(),
    };

    for (section_name, _) in list {
      let section_name: String = section_name.to_lowercase();

      match ltx.section(&section_name) {
        Some(section) => match Self::read_level(&section_name, section) {
          Ok(level) => levels.levels.push(level),
          Err(reason) => levels.skipped.push(SpawnSkippedGameLevel {
            name: Self::read(section, "name").map(|name| name.to_lowercase()),
            section: section_name,
            reason,
          }),
        },
        None => levels.skipped.push(SpawnSkippedGameLevel {
          reason: String::from("the list names it, but has no such section"),
          section: section_name,
          name: None,
        }),
      }
    }

    Ok(levels)
  }

  /// Finds the level of directory `name`.
  ///
  /// # Errors
  ///
  /// Returns an error when the list does not name the level or its entry was skipped.
  pub(crate) fn find(&self, name: &str) -> XrfResult<&SpawnGameLevel> {
    let name: String = name.to_lowercase();

    if let Some(level) = self.levels.iter().find(|level| level.name == name) {
      return Ok(level);
    }

    Err(XrfError::invalid(
      match self.skipped.iter().find(|level| level.name.as_deref() == Some(&name)) {
        Some(skipped) => format!(
          "Level {name}'s section [{}] in {}: {}",
          skipped.section,
          Self::PATH,
          skipped.reason
        ),
        None => format!("Level {name} is not one {} lists", Self::PATH),
      },
    ))
  }

  /// Reads a section's level, or returns the reason to skip it.
  fn read_level(section_name: &str, section: &Section) -> Result<SpawnGameLevel, String> {
    let field = |key: &str| Self::read(section, key).ok_or_else(|| format!("it has no {key}"));
    let name: String = field("name")?.to_lowercase();
    let id: String = field("id")?;

    Ok(SpawnGameLevel {
      section: section_name.to_owned(),
      caption: Self::read(section, "caption").unwrap_or_else(|| name.clone()),
      id: id
        .parse()
        .map_err(|_| format!("its id {id} is not one of the 0 to 255 a game graph holds"))?,
      offset: field("offset")?
        .parse::<Vector3d>()
        .map_err(|error| format!("its offset does not read: {error}"))?,
      name,
    })
  }

  fn read(section: &Section, key: &str) -> Option<String> {
    section.get(key).map(|value| value.trim().trim_matches('"').to_owned())
  }
}
