use xray_level::{LevelShaderEntry, LevelShadersChunk};
use xrf_renderer_contract::{StaticSectorImpostorSurface, StaticSectorSurface};

/// Surfaces of a level by the shader id its visuals carry.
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

  /// Suffix of the texture beside an impostor's atlas that holds its normals and hemisphere.
  const IMPOSTOR_NORMAL_SUFFIX: &'static str = "_nm";

  /// Creates a table; for a level without one, every surface has no textures.
  pub(crate) const fn of(entries: Option<&'a LevelShadersChunk>) -> Self {
    Self { entries }
  }

  /// Returns the surface of a shader id, whose material has the same index.
  pub(crate) fn get(&self, shader_id: u16) -> StaticSectorSurface {
    let textures: &[String] = self.get_textures(shader_id);

    StaticSectorSurface {
      material: shader_id,
      sky_visibility: Self::find_texture(textures, Self::HEMI_TEXTURE_SLOT, Self::HEMI_TEXTURE_PREFIX),
      lightmap: Self::find_texture(textures, Self::LIGHTMAP_TEXTURE_SLOT, Self::LIGHTMAP_TEXTURE_PREFIX),
    }
  }

  /// Returns the impostor surface of a shader id.
  pub(crate) fn get_impostor(&self, shader_id: u16) -> StaticSectorImpostorSurface {
    let atlas: Option<&String> = self.get_textures(shader_id).first().filter(|name| !name.is_empty());

    StaticSectorImpostorSurface {
      id: shader_id,
      base_texture: atlas.cloned(),
      normal_texture: atlas.map(|name| format!("{name}{}", Self::IMPOSTOR_NORMAL_SUFFIX)),
    }
  }

  fn get_textures(&self, shader_id: u16) -> &[String] {
    match self.entries.and_then(|it| it.entries.get(shader_id as usize)) {
      Some(LevelShaderEntry::Reference(reference)) => &reference.textures,
      _ => &[],
    }
  }

  /// Returns the texture of an entry's `slot`, or `None` when its name lacks the `prefix` of what the slot is for.
  fn find_texture(textures: &[String], slot: usize, prefix: &str) -> Option<String> {
    textures.get(slot).filter(|name| name.starts_with(prefix)).cloned()
  }
}
