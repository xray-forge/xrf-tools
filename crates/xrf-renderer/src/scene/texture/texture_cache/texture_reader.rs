use std::sync::Arc;

use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_error::XrfResult;
use xrf_renderer_contract::RenderAssetSource;

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::diffuse_alpha::DiffuseAlpha;
use crate::scene::texture::loaded_texture::LoadedTexture;
use crate::scene::texture::sequence::decoded_sequence::DecodedSequence;
use crate::scene::texture::sequence::texture_sequence::TextureSequence;
use crate::scene::texture::sequence::texture_sequence_frame::TextureSequenceFrame;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// How a slot's texture is read and decoded, taken to a loader thread: by its reference, as its role takes it, its
/// levels cut as the engine cuts them at `texture_lod`, its source's own or the renderer's, and what it derives kept in
/// the renderer's derived data cache, if there is one.
pub(super) struct TextureReader {
  pub(super) source: Arc<dyn RenderAssetSource>,
  pub(super) reference: String,
  pub(super) role: TextureRole,
  pub(super) lod: u32,
  pub(super) derived_data: Option<Arc<dyn DerivedDataCache>>,
}

impl TextureReader {
  /// The stamp of the texture's file as it is now, none where it has none.
  pub(super) fn get_stamp(&self) -> Option<u64> {
    self.source.get_texture_stamp(&self.reference)
  }

  /// Reads the texture: none where its source holds nothing for it, or why it cannot be drawn.
  pub(super) fn read(&self) -> Result<Option<LoadedTexture>, String> {
    let texture: XrfResult<Option<LoadedTexture>> = match self.role {
      TextureRole::TerrainHeight => self.read_heights().map(|it| it.map(LoadedTexture::Still)),
      // A sequence's frame list wins over a texture of the same name, as `CTexture::Load` looks for it first.
      role => match self.source.read_texture_sequence(&self.reference) {
        Ok(Some(bytes)) => self.read_sequence(&bytes),
        Ok(None) => role
          .get_rebuilt_alpha()
          .map_or_else(|| self.read_still(), |alpha| self.read_rebuilt(alpha))
          .map(|it| it.map(LoadedTexture::Still)),
        Err(error) => Err(error),
      },
    };

    texture.map_err(|error| error.to_string()).inspect_err(|error| {
      log::warn!("Texture '{}' cannot be drawn: {error}", self.reference);
    })
  }

  fn read_still(&self) -> XrfResult<Option<DecodedTexture>> {
    let dropped: u32 = self.get_dropped_levels(&self.reference);

    self
      .source
      .read_texture(&self.reference)?
      .map(|bytes| DecodedTexture::from_dds(&bytes).map(|texture| texture.without_levels(dropped)))
      .transpose()
  }

  /// A detail's height where the installation brings one, else integrated from its bump: what the cache kept from an
  /// earlier run for the bump's content where it holds it, integrated and kept for the next run where it does not.
  fn read_heights(&self) -> XrfResult<Option<DecodedTexture>> {
    if let Some(own) = self.read_still()? {
      return Ok(Some(own));
    }

    let Some(bump) = self
      .source
      .read_texture(&TextureRole::get_heights_bump(&self.reference))?
    else {
      return Ok(None);
    };
    let dropped: u32 = self.get_dropped_levels(&self.reference);
    let Some(derived_data) = &self.derived_data else {
      return DecodedTexture::from_bump_heights(&bump, dropped).map(Some);
    };
    let key: DerivedDataKey = DecodedTexture::get_cached_height_key(&bump, dropped);

    if let Some(cached) = derived_data
      .get(key)
      .as_deref()
      .and_then(DecodedTexture::from_cached_height)
    {
      return Ok(Some(cached));
    }

    let derived: DecodedTexture = DecodedTexture::from_bump_heights(&bump, dropped)?;

    derived_data.put(key, &derived.to_cached_height());

    Ok(Some(derived))
  }

  /// A diffuse rebuilt for its alpha (`DecodedTexture::rebuild_diffuse`), or as shipped where that has nothing to mend:
  /// what the cache kept from an earlier run for the file's content where it holds a file that reads or the empty entry
  /// that keeps the file, rebuilt and kept for the next run where it holds neither.
  fn read_rebuilt(&self, alpha: DiffuseAlpha) -> XrfResult<Option<DecodedTexture>> {
    let Some(bytes) = self.source.read_texture(&self.reference)? else {
      return Ok(None);
    };
    let dropped: u32 = self.get_dropped_levels(&self.reference);
    let as_shipped = || DecodedTexture::from_dds(&bytes).map(|texture| Some(texture.without_levels(dropped)));
    let Some(derived_data) = &self.derived_data else {
      return match DecodedTexture::rebuild_diffuse(&bytes, dropped, alpha)? {
        Some(rebuilt) => DecodedTexture::from_dds(&rebuilt).map(Some),
        None => as_shipped(),
      };
    };
    let key: DerivedDataKey = DecodedTexture::get_cached_diffuse_key(&bytes, dropped, alpha);

    match derived_data.get(key) {
      Some(cached) if cached.is_empty() => return as_shipped(),
      Some(cached) => {
        if let Ok(kept) = DecodedTexture::from_dds(&cached) {
          return Ok(Some(kept));
        }
      }
      None => {}
    }

    let Some(rebuilt) = DecodedTexture::rebuild_diffuse(&bytes, dropped, alpha)? else {
      derived_data.put(key, &[]);

      return as_shipped();
    };

    derived_data.put(key, &rebuilt);

    DecodedTexture::from_dds(&rebuilt).map(Some)
  }

  /// A sequence's frames as `CTexture::Load` reads a `.seq`: each loaded as any texture is by its own name and cut at
  /// `texture_lod` by it, one that cannot be had left out; none where no frame can.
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
          dropped_levels: self.get_dropped_levels(frame),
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

    Ok(DecodedSequence::read(reference, frames, sequence.timing).map(LoadedTexture::Sequence))
  }

  /// Levels cut off the top of a texture of its source. At full quality the listed textures load whole too, so the
  /// list is never read.
  fn get_dropped_levels(&self, reference: &str) -> u32 {
    TextureCache::get_dropped_levels(self.lod, self.lod > 0 && self.source.is_texture_reduced(reference))
  }
}
