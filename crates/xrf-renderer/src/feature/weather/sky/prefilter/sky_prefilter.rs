use std::ops::Range;

use xrf_renderer_contract::RenderReflectionProbeResolution;
use xrf_renderer_core::{GraphBuffer, GraphDeclaration, GraphTexture, StorageValue, UniformBinding};

use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::sky::prefilter::sky_prefilter_level::SkyPrefilterLevel;
use crate::feature::weather::sky::prefilter::sky_prefilter_parameters::SkyPrefilterParameters;
use crate::feature::weather::sky::prefilter::sky_prefilter_pass::SkyPrefilterPass;
use crate::feature::weather::sky::prefilter::sky_prefilter_uniform::SkyPrefilterUniform;
use crate::feature::weather::sky::prefilter::sky_refill::SkyRefill;
use crate::feature::weather::sky::prefilter::sky_refill_parts::SkyRefillParts;
use crate::feature::weather::sky::sky_parameters::SkyParameters;

/// Cube of the sky as drawn, prefiltered by roughness.
///
/// The first mip is the sky itself, or the reflection probe. Each later mip is blurred by the lobe of a rougher
/// surface, so a reflection that hits nothing reads the mip of its roughness. The frame's scheduler grants the refills.
pub(crate) struct SkyPrefilter {
  /// View of the whole cube with every mip, which the sky group binds.
  pub cube: wgpu::TextureView,
  /// Mips as the pass fills them, starting with the first.
  pub levels: Vec<SkyPrefilterLevel>,
  /// Size of the cube; a changed setting recreates it.
  pub probe: RenderReflectionProbeResolution,
  /// Schedule of the refills.
  pub refill: SkyRefill,
}

impl SkyPrefilter {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Most mips a cube of any size has; the pass names one dispatch for each.
  pub(crate) const MOST_LEVELS: u32 = 9;
  /// Faces of a cube.
  pub(crate) const FACES: u32 = 6;

  /// Creates a cube `probe` texels a side with its mips; the last mip is at roughness one.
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

    Self {
      cube,
      levels,
      probe,
      refill: SkyRefill::default(),
    }
  }

  /// Adds the passes that fill the cube this frame, one a mip.
  ///
  /// The first mip takes the face the reflection probe draws this frame, or the sky's own cubes without a probe. Each
  /// later mip is blurred from the mips before it.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    sky: &SkyParameters<'a>,
    reflection_probe: Option<&'a ReflectionProbeCube>,
  ) {
    let ViewRecord { passes, lit, .. } = record;
    let (lighting, exposure): (UniformBinding<LightingUniform>, GraphBuffer) = (lit.lighting, lit.exposure);
    let refilled: Option<SkyRefillParts> = self.refill.get_drawn();
    let empty: GraphTexture =
      bindings.import_view(&mut *graph, "sky prefilter none", &passes.fallback_textures.color_cube);

    for (index, level) in self.levels.iter().enumerate() {
      let source: GraphTexture = level.source.as_ref().map_or(empty, |before| {
        bindings.import_view(&mut *graph, "sky prefilter before", before)
      });
      let faces: GraphTexture = bindings.import_view(&mut *graph, "sky prefilter level", &level.target);

      if let (0, Some(cube)) = (index, reflection_probe) {
        cube.add_passes(GraphDeclaration::new(graph, bindings, runtime), record, sky, faces);

        continue;
      }

      let Some(refilled) = refilled else {
        continue;
      };
      let faces_filled: Range<u32> = refilled.get_faces(index);

      if faces_filled.is_empty() {
        continue;
      }

      let settings: UniformBinding<SkyPrefilterUniform> =
        runtime.push_uniform(&SkyPrefilterUniform::new(self, index, faces_filled.start));
      let parameters: SkyPrefilterParameters<'_> = SkyPrefilterParameters {
        sky_cube_0: sky.sky_cube_0,
        sky_cube_1: sky.sky_cube_1,
        sky_clouds_0: sky.sky_clouds_0,
        sky_clouds_1: sky.sky_clouds_1,
        sky_clamp: sky.sky_clamp,
        sky_repeat: sky.sky_repeat,
        source,
        lighting,
        exposure: StorageValue::new(exposure),
        settings,
        faces,
      };
      let (size, face_count): (u32, u32) = (level.size, faces_filled.len() as u32);

      graph
        .add_compute_pass(SkyPrefilterPass::PASSES[index])
        .parameters(&parameters)
        .record(move |context| {
          passes
            .weather
            .sky_prefilter
            .record(context, size, face_count, &parameters);
        });
    }
  }
}
