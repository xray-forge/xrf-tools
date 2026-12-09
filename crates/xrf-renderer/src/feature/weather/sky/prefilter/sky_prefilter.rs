use std::ops::Range;

use crate::contract::feature::tracing::render_reflection_probe_resolution::RenderReflectionProbeResolution;
use crate::feature::weather::sky::prefilter::sky_prefilter_level::SkyPrefilterLevel;

/// The sky as drawn, prefiltered by roughness into a cube's mips: the first mip the sky itself, each after it the sky
/// blurred by the lobe of a rougher surface, so a reflection that meets nothing reads the cube at the mip its
/// roughness names. Filled again as the frames' scheduler grants it, in parts where the reflection probe fills the
/// first mip, as the keyframes blend.
pub(crate) struct SkyPrefilter {
  /// The whole cube, every mip, which the sky group binds.
  pub cube: wgpu::TextureView,
  /// Each mip as the pass fills it, the first first.
  pub levels: Vec<SkyPrefilterLevel>,
  /// The size it was made at, which a changed setting remakes it for.
  pub probe: RenderReflectionProbeResolution,
}

impl SkyPrefilter {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// The most mips a size holds, which the pass names its dispatches by.
  pub(crate) const MOST_LEVELS: u32 = 9;
  /// A cube's faces.
  pub(crate) const FACES: u32 = 6;
  /// Parts a refill is cut in where the reflection probe fills the first mip, each as many texels, a mip a quarter of
  /// the one before: the second mip's faces one a part; then the third mip's first four faces; then its last two with
  /// every mip past it. So each mip is whole before a part reads it to blur the next.
  pub(crate) const REFILL_PARTS: u32 = Self::FACES + 2;
  /// The third mip's faces its first part of the two past the second mip's fills.
  const THIRD_FIRST_FACES: u32 = 4;

  /// The faces of mip `level` that `parts` parts of a refill, from part `first`, fill: of a refill cut in
  /// `REFILL_PARTS` where `is_parted`, the first mip none (the probe's) and the rest in the parts' order; of a refill
  /// whole, every mip's.
  pub(crate) fn get_refill_faces(level: usize, (first, parts): (u32, u32), is_parted: bool) -> Range<u32> {
    let last: u32 = (first + parts).min(Self::REFILL_PARTS);

    match (is_parted, level) {
      (false, _) => 0..Self::FACES,
      (true, 0) => 0..0,
      (true, 1) => first.min(Self::FACES)..last.min(Self::FACES),
      (true, 2) => Self::get_third_faces(first)..Self::get_third_faces(last),
      (true, _) if first < Self::REFILL_PARTS && last == Self::REFILL_PARTS => 0..Self::FACES,
      (true, _) => 0..0,
    }
  }

  /// The third mip's faces filled before part `part` of a refill cut in `REFILL_PARTS`.
  fn get_third_faces(part: u32) -> u32 {
    match part.saturating_sub(Self::FACES) {
      0 => 0,
      1 => Self::THIRD_FIRST_FACES,
      _ => Self::FACES,
    }
  }

  /// A cube `probe` texels a side with its mips, the first the reflection probe as drawn, or the sky; the last at
  /// roughness one.
  pub(crate) fn new(device: &wgpu::Device, probe: RenderReflectionProbeResolution) -> Self {
    let size: u32 = probe.get_size();
    let levels_count: u32 = probe.get_levels();
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("sky prefiltered"),
      size: wgpu::Extent3d {
        width: size,
        height: size,
        depth_or_array_layers: 6,
      },
      mip_level_count: levels_count,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let cube: wgpu::TextureView = texture.create_view(&wgpu::TextureViewDescriptor {
      label: Some("sky prefiltered"),
      dimension: Some(wgpu::TextureViewDimension::Cube),
      ..Default::default()
    });
    let levels: Vec<SkyPrefilterLevel> = (0..levels_count)
      .map(|level| SkyPrefilterLevel {
        size: size >> level,
        source: (level > 0).then(|| {
          texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("sky prefiltered before"),
            dimension: Some(wgpu::TextureViewDimension::Cube),
            base_mip_level: 0,
            mip_level_count: Some(level),
            ..Default::default()
          })
        }),
        target: texture.create_view(&wgpu::TextureViewDescriptor {
          label: Some("sky prefiltered level"),
          dimension: Some(wgpu::TextureViewDimension::D2Array),
          base_mip_level: level,
          mip_level_count: Some(1),
          ..Default::default()
        }),
      })
      .collect();

    Self { cube, levels, probe }
  }
}
