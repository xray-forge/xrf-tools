use xray_level::{LevelShaderEntry, LevelShadersChunk};

use crate::data::sector::sector_surface::SectorSurface;

/// Surfaces of a level by the shader id its drawables carry.
pub(crate) struct SectorSurfaceTable<'a> {
  entries: Option<&'a LevelShadersChunk>,
}

impl<'a> SectorSurfaceTable<'a> {
  /// Texture slot from which the forward shaders of a blended surface read baked light.
  const LIGHTMAP_TEXTURE_SLOT: usize = 1;

  /// Prefix of that texture, which another shader's second texture does not have.
  const LIGHTMAP_TEXTURE_PREFIX: &'static str = "lmap#";

  /// Texture slot from which the deferred renderer reads hemisphere and sun occlusion.
  const HEMI_TEXTURE_SLOT: usize = 2;

  /// Prefix of that texture by which the engine recognises a lightmapped entry.
  const HEMI_TEXTURE_PREFIX: &'static str = "lmap";

  /// Creates a table; for a level without one, every surface has no names.
  pub(crate) const fn of(entries: Option<&'a LevelShadersChunk>) -> Self {
    Self { entries }
  }

  /// Returns the surface of a shader id.
  pub(crate) fn get(&self, shader_id: u16) -> SectorSurface {
    let Some(LevelShaderEntry::Reference(reference)) = self.entries.and_then(|it| it.entries.get(shader_id as usize))
    else {
      return SectorSurface {
        shader_id,
        ..SectorSurface::default()
      };
    };

    SectorSurface {
      hemi: Self::find_texture(&reference.textures, Self::HEMI_TEXTURE_SLOT, Self::HEMI_TEXTURE_PREFIX),
      lightmap: Self::find_texture(
        &reference.textures,
        Self::LIGHTMAP_TEXTURE_SLOT,
        Self::LIGHTMAP_TEXTURE_PREFIX,
      ),
      shader_id,
      shader_name: Some(reference.shader.clone()),
      texture_name: reference.textures.first().cloned(),
    }
  }

  /// Returns the texture of an entry's `slot`, or `None` when its name lacks the `prefix` of what the slot is for.
  fn find_texture(textures: &[String], slot: usize, prefix: &str) -> Option<String> {
    textures.get(slot).filter(|name| name.starts_with(prefix)).cloned()
  }
}
