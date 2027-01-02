use std::sync::Arc;

use xrf_cache::{DerivedData, DerivedDataCache};
use xrf_error::XrfResult;
use xrf_material::MaterialNormalMap;
use xrf_renderer_contract::RenderAssetSource;

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::diffuse_alpha::DiffuseAlpha;
use crate::scene::texture::loaded_texture::LoadedTexture;
use crate::scene::texture::sequence::decoded_sequence::DecodedSequence;
use crate::scene::texture::sequence::texture_sequence::TextureSequence;
use crate::scene::texture::sequence::texture_sequence_frame::TextureSequenceFrame;
use crate::scene::texture::texture_cache::derived_diffuse::DerivedDiffuse;
use crate::scene::texture::texture_cache::derived_heights::DerivedHeights;
use crate::scene::texture::texture_cache::rebuilt_diffuse::RebuiltDiffuse;
use crate::scene::texture::texture_cache::streamed_texture_read::StreamedTextureRead;
use crate::scene::texture::texture_mip_chain::TextureMipChain;
use crate::scene::texture::texture_role::TextureRole;

/// Reader of a slot's texture on a loader thread, by its reference and role.
///
/// Keeps the levels within `max_size` texels a side, or more where a first read finds its views need them. Derived
/// textures are kept whole in the renderer's cache, if there is one.
pub(super) struct TextureReader {
  pub(super) source: Arc<dyn RenderAssetSource>,
  pub(super) reference: String,
  pub(super) role: TextureRole,
  /// Normal map that a height is derived from when it has no file of its own (`TextureRequest::normal_map`).
  pub(super) normal_map: Option<MaterialNormalMap>,
  pub(super) max_size: u32,
  /// First read of a streamed texture; `None` when its mips are already chosen.
  pub(super) streamed: Option<StreamedTextureRead>,
  pub(super) derived_data: Option<Arc<dyn DerivedDataCache>>,
}

impl TextureReader {
  /// Returns the current stamp of the texture's file, or `None` where it has none.
  pub(super) fn get_stamp(&self) -> Option<u64> {
    self.source.get_texture_stamp(&self.reference)
  }

  /// Reads the texture. Returns `None` when its source has no file for it, or the reason it cannot be drawn.
  pub(super) fn read(&self) -> Result<Option<LoadedTexture>, String> {
    let texture: XrfResult<Option<LoadedTexture>> = match self.role {
      TextureRole::TerrainHeight => self.read_heights().map(|it| it.map(|texture| self.limit(texture))),
      // A sequence's frame list wins over a texture of the same name, as in `CTexture::Load`.
      role => match self.source.read_texture_sequence(&self.reference) {
        Ok(Some(bytes)) => self.read_sequence(&bytes),
        Ok(None) => role
          .get_rebuilt_alpha()
          .map_or_else(|| self.read_still(), |alpha| self.read_rebuilt(alpha))
          .map(|it| it.map(|texture| self.limit(texture))),
        Err(error) => Err(error),
      },
    };

    texture.map_err(|error| error.to_string()).inspect_err(|error| {
      log::warn!("Texture '{}' cannot be drawn: {error}", self.reference);
    })
  }

  /// Returns a whole texture cut to the levels it keeps.
  fn limit(&self, mut texture: DecodedTexture) -> LoadedTexture {
    let max_size: u32 = self
      .streamed
      .as_ref()
      .map_or(self.max_size, |streamed| streamed.find_size(&texture, self.max_size));
    let chain: TextureMipChain = texture.limit_size(max_size);

    LoadedTexture::Still { texture, chain }
  }

  fn read_still(&self) -> XrfResult<Option<DecodedTexture>> {
    self
      .source
      .read_texture(&self.reference)?
      .map(|bytes| DecodedTexture::from_dds(&bytes))
      .transpose()
  }

  /// Reads a height from its own file, or integrates it from its normal map, through the cache.
  fn read_heights(&self) -> XrfResult<Option<DecodedTexture>> {
    if let Some(own) = self.read_still()? {
      return Ok(Some(own));
    }

    let Some(normal_map) = &self.normal_map else {
      return Ok(None);
    };
    let Some(bytes) = self.source.read_texture(&normal_map.texture)? else {
      return Ok(None);
    };

    DerivedHeights {
      reference: &self.reference,
      normal_map: &bytes,
      packing: normal_map.packing,
    }
    .read(self.derived_data.as_deref())
    .map(Some)
  }

  /// Reads a diffuse rebuilt for its alpha (`DecodedTexture::rebuild_diffuse`), through the cache, or as shipped when
  /// the rebuild changes nothing.
  fn read_rebuilt(&self, alpha: DiffuseAlpha) -> XrfResult<Option<DecodedTexture>> {
    let Some(bytes) = self.source.read_texture(&self.reference)? else {
      return Ok(None);
    };
    let rebuilt: RebuiltDiffuse = DerivedDiffuse {
      reference: &self.reference,
      shipped: &bytes,
      alpha,
    }
    .read(self.derived_data.as_deref())?;

    match rebuilt.texture {
      Some(texture) => Ok(Some(texture)),
      None => DecodedTexture::from_dds(&bytes).map(Some),
    }
  }

  /// Reads a sequence's frames as `CTexture::Load` does, each by its own name. A frame that fails is left out; `None`
  /// when none remains.
  fn read_sequence(&self, bytes: &[u8]) -> XrfResult<Option<LoadedTexture>> {
    let reference: &str = &self.reference;
    let sequence: TextureSequence = TextureSequence::parse(&String::from_utf8_lossy(bytes))?;
    let frames = sequence
      .frames
      .iter()
      .filter_map(|frame| match self.source.read_texture(frame) {
        Ok(Some(bytes)) => Some(TextureSequenceFrame {
          name: frame.clone(),
          bytes,
        }),
        Ok(None) => {
          log::warn!("Texture sequence '{reference}' leaves out frame '{frame}', which cannot be found");

          None
        }
        Err(error) => {
          log::warn!("Texture sequence '{reference}' leaves out frame '{frame}': {error}");

          None
        }
      });

    Ok(DecodedSequence::read(reference, frames, self.max_size, sequence.timing).map(LoadedTexture::Sequence))
  }
}
