use serde::Serialize;
use xrf_collections::HashSet;

use crate::describe::description::ArchiveReferenceStatus;
use crate::describe::particles::archive_particles_effect::ArchiveParticlesEffect;
use crate::describe::particles::archive_particles_group::ArchiveParticlesGroup;

/// Totals of a particle library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveParticlesLibrary {
  pub version: u16,
  pub effects: usize,
  pub groups: usize,
  /// Number of actions in all effects.
  pub actions: usize,
  /// Number of distinct textures of the effects. Many effects share one: vanilla has 125 for 921 effects.
  pub textures: usize,
  /// Number of distinct textures missing from the browsed subject.
  pub absent_textures: usize,
  /// Number of distinct effect names the groups use but the library does not define.
  pub undefined_effects: usize,
}

impl ArchiveParticlesLibrary {
  /// Sums up a library from its described effects and groups.
  pub fn of(version: u16, effects: &[ArchiveParticlesEffect], groups: &[ArchiveParticlesGroup]) -> Self {
    let mut textures: HashSet<&str> = HashSet::new();
    let mut absent: HashSet<&str> = HashSet::new();

    for texture in effects.iter().filter_map(|effect| effect.texture.as_ref()) {
      textures.insert(texture.name.as_str());

      if texture.status != ArchiveReferenceStatus::Present {
        absent.insert(texture.name.as_str());
      }
    }

    Self {
      version,
      effects: effects.len(),
      groups: groups.len(),
      actions: effects.iter().map(|effect| effect.actions_count).sum(),
      textures: textures.len(),
      absent_textures: absent.len(),
      undefined_effects: Self::count_undefined(groups),
    }
  }

  /// Counts the distinct effect names, child slots included, that the groups use but the library does not define.
  fn count_undefined(groups: &[ArchiveParticlesGroup]) -> usize {
    let mut undefined: HashSet<&str> = HashSet::new();

    for group in groups {
      for slot in &group.effects {
        for named in [
          Some(&slot.effect),
          slot.on_birth.as_ref(),
          slot.on_play.as_ref(),
          slot.on_dead.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
          if !named.is_defined {
            undefined.insert(named.name.as_str());
          }
        }
      }
    }

    undefined.len()
  }
}
