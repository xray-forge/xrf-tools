use std::fmt::{Display, Formatter, Result};

use crate::data::group::particle_group_child::ParticleGroupChild;

/// A fault [`crate::ParticlesFile::validate`] finds, which the SDK's particle editor refuses to save
/// (`CParticleTool::Validate`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParticlesFileIssue {
  /// `CPEDef::Validate`: the effect has no `KillOld` action, so its particles never die of age.
  MissingKillOld { effect: String },
  /// The effect's editor data does not decode, so the SDK could not open the effect.
  UnreadableEditorData { effect: String, message: String },
  /// `CPGDef::Validate`: a group plays an effect the library does not define.
  UndefinedEffect { group: String, effect: String },
  /// `CPGDef::Validate`: a group effect spawns a child on an event but does not name it.
  UnnamedChild {
    group: String,
    effect: String,
    child: ParticleGroupChild,
  },
}

impl Display for ParticlesFileIssue {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    match self {
      Self::MissingKillOld { effect } => write!(formatter, "Particle effect '{effect}' has no KillOld action"),
      Self::UnreadableEditorData { effect, message } => {
        write!(
          formatter,
          "Particle effect '{effect}' has editor data that does not read: {message}"
        )
      }
      Self::UndefinedEffect { group, effect } => {
        write!(formatter, "Particle group '{group}' plays undefined effect '{effect}'")
      }
      Self::UnnamedChild { group, effect, child } => write!(
        formatter,
        "Particle group '{group}' effect '{effect}' spawns a {child:?} child but names none"
      ),
    }
  }
}
