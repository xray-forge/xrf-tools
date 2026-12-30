use serde::Serialize;
use xray_particles::{ParticleActionType, ParticleEffect, ParticleGroup};

/// Summary of one effect or group of a library.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum ParticleListEntry {
  /// Effect with its sprite, particle limit, actions and duration.
  Effect {
    name: String,
    /// Shader of the sprite, as `shaders.xr` or a script names it; absent for an effect without a sprite.
    shader: Option<String>,
    /// Textures of the sprite, split from the comma-separated list as the engine does, base first.
    textures: Vec<String>,
    max_particles: u32,
    /// Types of the actions, in the order they run.
    actions: Vec<ParticleActionType>,
    /// Duration in seconds; absent or not above zero for an effect that loops.
    time_limit: Option<f32>,
  },
  /// Group with its effects, their children and its duration.
  Group {
    name: String,
    effects: Vec<String>,
    /// Effects spawned as children on playing, on a particle's birth or on its death, each listed once.
    children: Vec<String>,
    /// Duration in seconds; not above zero for a group that loops.
    time_limit: f32,
  },
}

impl ParticleListEntry {
  pub(crate) fn of_effect(effect: &ParticleEffect) -> Self {
    Self::Effect {
      name: effect.name.clone(),
      shader: effect.sprite.as_ref().map(|sprite| sprite.shader_name.clone()),
      textures: effect
        .sprite
        .as_ref()
        .map(|sprite| sprite.list_textures())
        .unwrap_or_default(),
      max_particles: effect.max_particles,
      actions: effect.actions.iter().map(ParticleActionType::get_action_type).collect(),
      time_limit: effect.time_limit,
    }
  }

  pub(crate) fn of_group(group: &ParticleGroup) -> Self {
    let mut children: Vec<String> = Vec::new();

    for (_, child) in group.effects.iter().flat_map(|effect| effect.list_children()) {
      if !children.iter().any(|it| it == child) {
        children.push(child.to_owned());
      }
    }

    Self::Group {
      name: group.name.clone(),
      effects: group.effects.iter().map(|effect| effect.name.clone()).collect(),
      children,
      time_limit: group.time_limit,
    }
  }

  pub(crate) fn get_name(&self) -> &str {
    match self {
      Self::Effect { name, .. } | Self::Group { name, .. } => name,
    }
  }

  /// Formats the entry as a line: its kind, name and summary.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Effect {
        name,
        shader,
        textures,
        max_particles,
        actions,
        ..
      } => format!(
        "effect {name} ({}, {}, {max_particles} particles, {} actions)",
        shader.as_deref().unwrap_or("no sprite"),
        if textures.is_empty() {
          String::from("no texture")
        } else {
          textures.join(", ")
        },
        actions.len()
      ),
      Self::Group {
        name,
        effects,
        children,
        ..
      } => format!("group {name} ({} effects, {} children)", effects.len(), children.len()),
    }
  }
}
