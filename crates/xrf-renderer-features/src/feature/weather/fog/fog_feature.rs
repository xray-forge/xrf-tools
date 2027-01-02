use xrf_renderer_contract::{RenderAppliedHeightFog, RenderFogSettings, RenderLighting, RenderViewOptions};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor};
use xrf_renderer_scene::{LevelTime, ViewTargets};

use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::fog::fog_scattering_parameters::FogScatteringParameters;
use crate::feature::weather::fog::fog_scattering_pass::FogScatteringPass;
use crate::feature::weather::fog::fog_scattering_stage::FogScatteringStage;
use crate::feature::weather::fog::fog_scattering_uniform::FogScatteringUniform;

/// Camera sky visibility at which the height fog is gone, then the sky visibility at which it is whole: the whole sky
/// open, `OPEN_SKY` of `static/gbuffer.wgsl`.
const INDOOR_SKY_VISIBILITY_FADE: (f32, f32) = (0.03, 0.08);

/// Weather fog beyond the distance fog: the height fog applied this frame, and the three stages of its scattering over
/// the scene.
#[derive(Default)]
pub struct FogFeature {
  height: Option<RenderAppliedHeightFog>,
  stages: Option<[FogScatteringUniform; 3]>,
}

impl FogFeature {
  /// Returns the share of the height fog seen by a camera at `camera_sky_visibility`.
  ///
  /// It rises smoothly from none indoors to one outdoors, by how open the sky is. Without a sky visibility the fog is
  /// whole.
  pub fn get_indoor_share(camera_sky_visibility: Option<f32>) -> f32 {
    camera_sky_visibility.map_or(1.0, |sky_visibility| {
      let share: f32 = ((sky_visibility - INDOOR_SKY_VISIBILITY_FADE.0)
        / (INDOOR_SKY_VISIBILITY_FADE.1 - INDOOR_SKY_VISIBILITY_FADE.0))
        .clamp(0.0, 1.0);

      share * share * (3.0 - 2.0 * share)
    })
  }

  /// Prepares this frame's fog: the height fog, faded indoors by `camera_sky_visibility`, and the scattering stages for
  /// a frame `size` texels across.
  pub(crate) fn prepare(
    &mut self,
    options: &RenderViewOptions,
    lighting: &RenderLighting,
    size: Option<(u32, u32)>,
    time: LevelTime,
    camera_sky_visibility: Option<f32>,
  ) {
    let fog: &RenderFogSettings = &options.features.fog;
    let is_fogged: bool = options.mode.is_lit && options.show.is_fogged && lighting.fog.is_some();
    let noise_time: f32 = time.get_phase(FogScatteringUniform::NOISE_PERIOD);

    self.stages =
      size.and_then(|size| FogScatteringUniform::for_view(options, lighting.fog.as_ref(), size, noise_time));
    self.height = (is_fogged && fog.is_height_fog()).then(|| RenderAppliedHeightFog {
      height: fog.height,
      density: fog.density,
      sun_color: fog.sun_color,
      scattering: self.stages.map_or(0.0, |stages| stages[0].intensity),
      indoor_share: Self::get_indoor_share(camera_sky_visibility),
    });
  }

  /// Returns the height fog applied this frame, or none when it is not drawn.
  pub(crate) fn get_applied(&self) -> Option<RenderAppliedHeightFog> {
    self.height
  }

  /// Adds the scattering and returns the scene the later passes read and draw into.
  ///
  /// The scene is blurred to a quarter and then to half its size, and scattered at full size into a new target. Without
  /// scattering the scene itself is returned.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      handles: targets,
      lit,
      ..
    }: ViewRecord<'a>,
  ) -> GraphTexture {
    let Some(stages) = self.stages else {
      return targets.scene;
    };
    let mut create = |label: &'static str, stage: &FogScatteringUniform, format: wgpu::TextureFormat| {
      graph.create_texture(GraphTextureDescriptor::new_2d(
        label,
        stage.size.x as u32,
        stage.size.y as u32,
        format,
      ))
    };
    let quarter: GraphTexture = create("fog scattered quarter", &stages[0], FogScatteringPass::BLURRED);
    let half: GraphTexture = create("fog scattered half", &stages[1], FogScatteringPass::BLURRED);
    let scattered: GraphTexture = create("fog scattered", &stages[2], ViewTargets::SCENE);

    let mut add_stage = |stage: FogScatteringStage, uniform: &FogScatteringUniform, drawn: FogScatteringTargets| {
      let parameters: FogScatteringParameters<'_> = FogScatteringParameters {
        source: drawn.source,
        blurred: drawn.blurred,
        source_sampler: passes.weather.fog_scattering.get_sampler(),
        depth_target: targets.depth,
        lighting: lit.lighting,
        scattering: runtime.push_uniform(uniform),
      };

      graph
        .add_raster_pass(stage.get_label())
        .parameters(&parameters)
        .color(GraphColorAttachment::new(
          drawn.written,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(move |context| passes.weather.fog_scattering.record(context, view, &parameters, stage));
    };

    add_stage(
      FogScatteringStage::Quarter,
      &stages[0],
      FogScatteringTargets {
        source: targets.scene,
        blurred: targets.nothing,
        written: quarter,
      },
    );
    add_stage(
      FogScatteringStage::Half,
      &stages[1],
      FogScatteringTargets {
        source: quarter,
        blurred: targets.nothing,
        written: half,
      },
    );
    add_stage(
      FogScatteringStage::Scattering,
      &stages[2],
      FogScatteringTargets {
        source: targets.scene,
        blurred: half,
        written: scattered,
      },
    );

    scattered
  }
}

impl ViewFeature for FogFeature {}

/// Textures a scattering stage reads and writes; `blurred` is the result of the stage before.
struct FogScatteringTargets {
  source: GraphTexture,
  blurred: GraphTexture,
  written: GraphTexture,
}
