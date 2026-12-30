use xrf_renderer_contract::RenderTextureState;
use xrf_renderer_core::UploadContext;
use xrf_streaming::{StagingBudget, StagingReservation};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::loaded_texture::LoadedTexture;
use crate::scene::texture::sequence::played_sequence::PlayedSequence;
use crate::scene::texture::staged_texture::StagedTexture;
use crate::scene::texture::texture_mip_chain::TextureMipChain;
use crate::scene::texture::texture_role::TextureRole;

/// Texture of a slot, created and staged on a loader thread (`StagedTexture`), ready to record and bind.
pub(super) struct ReadyTexture {
  pub(super) view: wgpu::TextureView,
  /// Staged levels, both of a sequence's frames and of its shown texture.
  pub(super) staged: Vec<StagedTexture>,
  /// Sequence to play into the texture, if it is one.
  pub(super) sequence: Option<PlayedSequence>,
  /// Size, levels and layout for the slot's report.
  pub(super) state: RenderTextureState,
  /// Mip chain of its file; `None` for a sequence.
  pub(super) chain: Option<TextureMipChain>,
  /// Whether it is a distortion map without blue, which never blurs the frame.
  pub(super) is_blue_free: bool,
  /// GPU bytes of its textures, including a sequence's frames.
  pub(super) bytes: u64,
  /// Reservation of the staging bytes in the loads' budget, held until the copies are recorded.
  pub(super) reservation: StagingReservation,
}

impl ReadyTexture {
  /// Creates and stages a loaded texture of a `role`, reserving its staging bytes from `budget`.
  ///
  /// Fails with the reason when the texture exceeds the device's limits or memory, or is a cube or volume, since the
  /// bindless array holds only two dimensional textures.
  pub(super) fn stage(
    uploads: &UploadContext,
    budget: &StagingBudget,
    loaded: LoadedTexture,
    role: TextureRole,
  ) -> Result<Self, String> {
    let texture: &DecodedTexture = loaded.get_decoded();
    // A single invalid view would invalidate the whole bindless group and every surface with it.
    let limits: wgpu::Limits = uploads.get_device().limits();

    if !texture.is_within(&limits) {
      return Err(format!(
        "{} by {} texels in {} layers, past the {} a side and {} layers the device holds",
        texture.width, texture.height, texture.layers, limits.max_texture_dimension_2d, limits.max_texture_array_layers
      ));
    }

    // A sequence's frames are layers of one flat texture, so only a single texture is checked.
    if let LoadedTexture::Still { texture, .. } = &loaded
      && !texture.is_flat()
    {
      let kind: &str = if texture.is_volume { "a volume" } else { "a cube map" };

      return Err(format!("It is {kind}, and a level texture is drawn flat"));
    }

    let state: RenderTextureState = RenderTextureState::Loaded {
      width: texture.width,
      height: texture.height,
      levels: texture.levels.len() as u32,
      layout: texture.layout.clone(),
      is_expanded: texture.is_expanded,
    };
    let is_blue_free: bool = role == TextureRole::Distortion && !texture.has_blue();
    let (view, staged, sequence): (wgpu::TextureView, Vec<StagedTexture>, Option<PlayedSequence>) = match &loaded {
      LoadedTexture::Still { texture, .. } => {
        let staged: StagedTexture = texture
          .stage_layers(uploads, "level texture", 1, wgpu::TextureUsages::empty())
          .map_err(|error| error.to_string())?;
        let view: wgpu::TextureView = staged
          .get_texture()
          .create_view(&wgpu::TextureViewDescriptor::default());

        (view, vec![staged], None)
      }
      LoadedTexture::Sequence(sequence) => {
        let (played, view, staged) = PlayedSequence::stage(uploads, sequence).map_err(|error| error.to_string())?;

        (view, Vec::from(staged), Some(played))
      }
    };

    let bytes: u64 = staged.iter().map(StagedTexture::get_bytes).sum();
    let reservation: StagingReservation = budget.reserve(staged.iter().map(StagedTexture::get_staging_bytes).sum());

    Ok(Self {
      view,
      staged,
      sequence,
      state,
      chain: loaded.get_chain(),
      is_blue_free,
      bytes,
      reservation,
    })
  }
}
