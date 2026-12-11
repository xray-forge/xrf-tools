use serde::{Deserialize, Serialize};
use xrf_extension::XrayExtensionOf;
use xrf_particles::ParticlesFile;
use xrf_vfs::XrayLogicalPath;

use crate::form::{ModelForm, ParticlesForm, SourceForm, SpawnForm};

/// How a file of gamedata, or a level's directory of them, and its rawdata become each other.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssetRule {
  /// The same file on both sides: every kind no other rule has a source form for, and a file its form does not support
  /// or would not give back.
  Kept,
  /// A game's spawn, as the levels it is built from.
  GameSpawn,
  /// A level's directory, as the scene it is built from.
  Level,
  /// A model, as the object it is exported from.
  Model,
  /// The particle library, as a directory of its effects and groups.
  Particles,
  /// A game's or a level's spawn, as a directory of its objects.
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

  /// The rule a command line names, by [`Self::as_str`]; none for another name.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|rule| rule.as_str() == name)
  }

  /// The rule with a source form for the gamedata file at `path`, or the kept one. The level and the game spawn rules
  /// take more than a file, which a path alone does not tell.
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

  /// The rule's name, as a record's unit carries it.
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

  /// The version of what the rule makes of its inputs, raised with every change of it. A level is recorded by its parts,
  /// each with a version of its own (`LevelPart::get_version`), so the level rule's keys no record.
  pub const fn get_version(self) -> u32 {
    match self {
      Self::GameSpawn | Self::Kept | Self::Level | Self::Particles | Self::Spawn => 1,
      Self::Model => 2,
    }
  }

  /// The files the rule holds one file as in rawdata, or none for one held as it is and for one no file
  /// alone is converted into.
  pub(crate) fn get_source_form(self) -> Option<&'static dyn SourceForm> {
    match self {
      Self::GameSpawn | Self::Kept | Self::Level => None,
      Self::Model => Some(&ModelForm),
      Self::Particles => Some(&ParticlesForm),
      Self::Spawn => Some(&SpawnForm),
    }
  }
}
