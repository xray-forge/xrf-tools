use xrf_renderer_contract::{RenderAppliedHeightFog, RenderFogSettings, RenderLighting, RenderViewOptions};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor};

use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::fog::fog_scattering_parameters::FogScatteringParameters;
use crate::feature::weather::fog::fog_scattering_pass::FogScatteringPass;
use crate::feature::weather::fog::fog_scattering_stage::FogScatteringStage;
use crate::feature::weather::fog::fog_scattering_uniform::FogScatteringUniform;
use crate::frame::targets::view_targets::ViewTargets;
use crate::scene::level::level_time::LevelTime;

/// The camera hemi under which the height fog is gone and over which it is whole, about the engine's indoors at `0.05`
/// (`CGamePersistent::WeathersUpdate`).
const INDOOR_HEMI_FADE: (f32, f32) = (0.03, 0.1);

/// The weather's fog past the engine's own: the height fog as applied this frame, and its scattering's three stages
/// over the scene.
#[derive(Default)]
pub(crate) struct FogFeature {
  height: Option<RenderAppliedHeightFog>,
  stages: Option<[FogScatteringUniform; 3]>,
}

impl FogFeature {
  /// The share of the height fog a camera standing at a hemi (`camera_hemi`, none where the level gives none) sees: none
  /// indoors, rising smoothly to whole outdoors, by its hemi as the engine tells indoors.
  pub(crate) fn get_indoor_share(camera_hemi: Option<f32>) -> f32 {
    camera_hemi.map_or(1.0, |hemi| {
      let share: f32 = ((hemi - INDOOR_HEMI_FADE.0) / (INDOOR_HEMI_FADE.1 - INDOOR_HEMI_FADE.0)).clamp(0.0, 1.0);

      share * share * (3.0 - 2.0 * share)
    })
  }

  /// Takes this frame's fog: the height fog where the view draws the weather's fog, faded indoors by the
  /// camera's hemi (`camera_hemi`), and the scattering's stages for a frame `size` texels across.
  pub(crate) fn prepare(
    &mut self,
    options: &RenderViewOptions,
    lighting: &RenderLighting,
    size: Option<(u32, u32)>,
    time: LevelTime,
    camera_hemi: Option<f32>,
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
      indoor_share: Self::get_indoor_share(camera_hemi),
    });
  }

  /// The height fog as applied this frame, where the height fog draws.
  pub(crate) fn get_applied(&self) -> Option<RenderAppliedHeightFog> {
    self.height
  }

  /// Adds the scattering over the scene: the blurs to a quarter and to half its size, then the scattering at its size
  /// into a target of its own, which it answers as the scene every pass after it reads and draws into; the scene itself
  /// where it does not scatter.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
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
    let empty: GraphTexture = bindings.import_view(
      &mut *graph,
      "fog scattering empty",
      passes.weather.fog_scattering.get_empty(),
    );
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
        blurred: empty,
        written: quarter,
      },
    );
    add_stage(
      FogScatteringStage::Half,
      &stages[1],
      FogScatteringTargets {
        source: quarter,
        blurred: empty,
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

/// What a stage of the scattering reads, the blur before it among them, and the target it draws into.
struct FogScatteringTargets {
  source: GraphTexture,
  blurred: GraphTexture,
  written: GraphTexture,
}
