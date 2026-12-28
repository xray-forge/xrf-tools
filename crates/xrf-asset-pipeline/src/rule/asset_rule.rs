use serde::{Deserialize, Serialize};
use xray_particles::ParticlesFile;
use xrf_extension::XrayExtensionOf;
use xrf_vfs::XrayLogicalPath;

use crate::form::{ModelForm, ParticlesForm, SourceForm, SpawnForm};

/// Rule that converts a gamedata file, or a level's directory, into rawdata and back.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssetRule {
  /// The same file on both sides: any kind without a source form, and a file that its form does not support or would
  /// not give back.
  Kept,
  /// Game spawn, as a recipe naming the levels it is built from.
  GameSpawn,
  /// Level's directory, as the scene it is built from.
  Level,
  /// Model, as the object it is exported from.
  Model,
  /// Particle library, as a directory of its effects and groups.
  Particles,
  /// Spawn of a game or a level, as a directory of its objects.
  Spawn,
}

impl AssetRule {
  /// Every rule, in the order a command line lists them.
  pub const ALL: [Self; 6] = [
    Self::Kept,
    Self::Model,
    Self::Particles,
    Self::Spawn,
    Self::Level,
    Self::GameSpawn,
  ];

  const SPAWN_EXTENSION: &'static str = "spawn";

  /// Finds the rule with this command-line name, as [`Self::as_str`] returns it.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|rule| rule.as_str() == name)
  }

  /// Returns the rule with a source form for the gamedata file at `path`, or the kept rule. Never returns the level or
  /// game spawn rule, which a path alone cannot tell.
  pub(crate) fn of_asset(path: &XrayLogicalPath) -> Self {
    if path.as_str() == ParticlesFile::FILE_NAME {
      Self::Particles
    } else if XrayExtensionOf::of(path.as_str()).as_str() == Some(Self::SPAWN_EXTENSION) {
      Self::Spawn
    } else if ModelForm::is_of(path) {
      Self::Model
    } else {
      Self::Kept
    }
  }

  /// Returns the rule's name, as in the record.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::GameSpawn => "game-spawn",
      Self::Kept => "kept",
      Self::Level => "level",
      Self::Model => "model",
      Self::Particles => "particles",
      Self::Spawn => "spawn",
    }
  }

  /// Returns the version of the rule's output, raised whenever the same inputs give another result. Levels are recorded
  /// by part, each with its own version (`LevelPart::get_version`), so no record uses the level rule's version.
  pub const fn get_version(self) -> u32 {
    match self {
      Self::GameSpawn | Self::Kept | Self::Level | Self::Particles | Self::Spawn => 1,
      Self::Model => 2,
    }
  }

  /// Returns the rule's source form; `None` for the kept rule and for rules that convert more than one file.
  pub(crate) fn get_source_form(self) -> Option<&'static dyn SourceForm> {
    match self {
      Self::GameSpawn | Self::Kept | Self::Level => None,
      Self::Model => Some(&ModelForm),
      Self::Particles => Some(&ParticlesForm),
      Self::Spawn => Some(&SpawnForm),
    }
  }
}
