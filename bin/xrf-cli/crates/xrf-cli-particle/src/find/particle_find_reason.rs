use serde::Serialize;
use xray_particles::{ParticleActionType, ParticleGroupChild};

/// One way an effect or group matched a query; names are spelled as in the library.
#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub(crate) enum ParticleFindReason {
  /// Texture sampled by an effect's sprite.
  Texture(String),
  /// Shader of an effect's sprite.
  Shader(String),
  /// Type of an action an effect runs.
  Action(ParticleActionType),
  /// Effect played by a group.
  Effect(String),
  /// Effect spawned by a group when one of its effects starts playing.
  PlayChild(String),
  /// Effect spawned by a group at each particle birth in one of its effects.
  BirthChild(String),
  /// Effect spawned by a group at each particle death in one of its effects.
  DeathChild(String),
}

impl ParticleFindReason {
  /// Returns the reason for a group that spawns `effect` as a child, by the moment of the spawn.
  pub(crate) fn of_child(child: ParticleGroupChild, effect: &str) -> Self {
    match child {
      ParticleGroupChild::Play => Self::PlayChild(effect.to_owned()),
      ParticleGroupChild::Birth => Self::BirthChild(effect.to_owned()),
      ParticleGroupChild::Death => Self::DeathChild(effect.to_owned()),
    }
  }

  /// Formats the reason as its kind and value.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Texture(texture) => format!("texture {texture}"),
      Self::Shader(shader) => format!("shader {shader}"),
      Self::Action(action) => format!("action {action}"),
      Self::Effect(effect) => format!("effect {effect}"),
      Self::PlayChild(effect) => format!("play child {effect}"),
      Self::BirthChild(effect) => format!("birth child {effect}"),
      Self::DeathChild(effect) => format!("death child {effect}"),
    }
  }
}
