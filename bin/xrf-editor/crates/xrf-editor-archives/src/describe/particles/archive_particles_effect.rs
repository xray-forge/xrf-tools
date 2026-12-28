use serde::Serialize;
use xray_particles::{ParticleActionType, ParticleEffect};
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// One particle effect of the library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveParticlesEffect {
  pub name: String,
  /// Maximum number of particles alive at once, `max_particles`.
  pub max_particles: u32,
  /// Duration of the effect in seconds, absent when it runs until stopped.
  pub time_limit: Option<f32>,
  /// Blender of the sprite, a definition in `shaders.xr`, so it is text and not a file reference; absent for an effect
  /// without a sprite.
  pub shader: Option<String>,
  /// Texture of the sprite, absent for an effect without one.
  pub texture: Option<ArchiveReference>,
  /// Kinds of the effect's actions, each once, in the order of first use.
  pub actions: Vec<String>,
  /// Number of actions, including repeated kinds.
  pub actions_count: usize,
  pub flags: u32,
}

impl ArchiveParticlesEffect {
  /// Describes every effect of a library and resolves its texture.
  pub fn of_all(source: &ArchiveDescribeSource<'_>, effects: &[ParticleEffect]) -> Vec<Self> {
    effects
      .iter()
      .map(|effect| Self {
        name: effect.name.clone(),
        max_particles: effect.max_particles,
        time_limit: effect.time_limit,
        shader: effect.sprite.as_ref().map(|sprite| sprite.shader_name.clone()),
        texture: effect
          .sprite
          .as_ref()
          .map(|sprite| ArchiveReference::resolve(source, XrayAssetType::Dds, &sprite.texture_name)),
        actions: Self::list_action_kinds(effect),
        actions_count: effect.actions.len(),
        flags: effect.flags,
      })
      .collect()
  }

  /// Lists the kinds of an effect's actions, each once, in the order of first use.
  fn list_action_kinds(effect: &ParticleEffect) -> Vec<String> {
    let mut kinds: Vec<String> = Vec::new();

    for action in &effect.actions {
      let kind: String = ParticleActionType::get_action_type(action).to_string();

      if !kinds.contains(&kind) {
        kinds.push(kind);
      }
    }

    kinds
  }
}
