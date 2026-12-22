use xrf_renderer_contract::RenderTextureState;
use xrf_streaming::{StagingBudget, StagingReservation};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::loaded_texture::LoadedTexture;
use crate::scene::texture::sequence::played_sequence::PlayedSequence;
use crate::scene::texture::staged_texture::StagedTexture;
use crate::scene::texture::texture_role::TextureRole;

/// A slot's texture made on the GPU and staged by the loader thread that read it (`StagedTexture`), so the render
/// thread only records its copies and binds it.
pub(super) struct ReadyTexture {
  pub(super) view: wgpu::TextureView,
  /// Its levels, a sequence's frames and shown texture both, waiting for a frame to record their copies.
  pub(super) staged: Vec<StagedTexture>,
  /// The sequence played into its texture, where it is one.
  pub(super) sequence: Option<PlayedSequence>,
  /// Its sides, levels and layout, as its slot reports it.
  pub(super) state: RenderTextureState,
  /// Whether it is a distortion map with no blue, which never blurs the frame.
  pub(super) is_blue_free: bool,
  /// Bytes its textures hold on the GPU, a sequence's frames with its shown texture.
  pub(super) bytes: u64,
  /// Its staging buffers' bytes, held against the loads' staging budget until their copies are recorded.
  pub(super) reservation: StagingReservation,
}

impl ReadyTexture {
  /// Makes and stages a loaded texture of a `role`, its staging buffers' bytes reserved from `budget`, or says why it
  /// cannot be: past what the device holds or has memory for, or a cube or volume, since the
  /// bindless array holds two dimensional textures alone and a sequence stacks flat frames.
  pub(super) fn stage(
    device: &wgpu::Device,
    budget: &StagingBudget,
    loaded: LoadedTexture,
    role: TextureRole,
  ) -> Result<Self, String> {
    let texture: &DecodedTexture = loaded.get_decoded();
    // One view the device refuses would make the whole bindless group invalid, and every surface with it.
    let limits: wgpu::Limits = device.limits();

    if !texture.is_within(&limits) {
      return Err(format!(
        "{} by {} texels in {} layers, past the {} a side and {} layers the device holds",
        texture.width, texture.height, texture.layers, limits.max_texture_dimension_2d, limits.max_texture_array_layers
      ));
    }

    // Refused rather than drawn by its first face. A sequence's frames stand as layers of one flat texture.
    if let LoadedTexture::Still(still) = &loaded
      && !still.is_flat()
    {
      let kind: &str = if still.is_volume { "a volume" } else { "a cube map" };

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
      LoadedTexture::Still(texture) => {
        let staged: StagedTexture = texture
          .stage_layers(device, "level texture", 1, wgpu::TextureUsages::empty())
          .map_err(|error| error.to_string())?;
        let view: wgpu::TextureView = staged
          .get_texture()
          .create_view(&wgpu::TextureViewDescriptor::default());

        (view, vec![staged], None)
      }
      LoadedTexture::Sequence(sequence) => {
        let (played, view, staged) = PlayedSequence::stage(device, sequence).map_err(|error| error.to_string())?;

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
      is_blue_free,
      bytes,
      reservation,
    })
  }
}
