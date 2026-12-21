use xrf_error::XrfResult;

use crate::feature::page::helper_pick_pass::HelperPickPass;
use crate::feature::scene::ai_map::ai_map_pass::AiMapPass;
use crate::feature::scene::calibration::calibration_pass::CalibrationPass;
use crate::feature::scene::grass::colour::grass_colour_pass::GrassColourPass;
use crate::feature::scene::grass::grass_pass::GrassPass;
use crate::feature::scene::grass::slots::grass_slot_light_pass::GrassSlotLightPass;
use crate::feature::scene::pyramid::depth_pyramid_pass::DepthPyramidPass;
use crate::feature::scene::quad_overdraw::quad_overdraw_pass::QuadOverdrawPass;
use crate::feature::scene::statics::cull::static_cull_pass::StaticCullPass;
use crate::feature::scene::statics::gbuffer::static_gbuffer_pass::StaticGBufferPass;
use crate::pass::build::pass_build::PassBuild;
use crate::pass::build::pipeline_source::PipelineSource;
#[cfg(test)]
use crate::shader::generated_modules::GeneratedModules;

/// The passes drawing the scene into the G-buffer: the static scene's cull, its depth pyramid and its draws, the grass,
/// its colours and its slots' light view, the quad overdraw's and the AI map's views, and the calibration props; and the
/// pass the helpers over it are picked by.
pub(crate) struct ScenePasses {
  pub cull: StaticCullPass,
  pub gbuffer: StaticGBufferPass,
  pub quad_overdraw: QuadOverdrawPass,
  pub pyramid: DepthPyramidPass,
  pub grass: GrassPass,
  pub grass_colours: GrassColourPass,
  pub grass_slot_light: GrassSlotLightPass,
  pub ai_map: AiMapPass,
  pub calibration: CalibrationPass,
  pub helper_pick: HelperPickPass,
}

impl ScenePasses {
  /// Builds every pass at once, each on a thread of its own.
  ///
  /// # Errors
  ///
  /// Returns an error when a pass's shaders do not compose or compile.
  pub(crate) fn new(build: PassBuild<'_>) -> XrfResult<Self> {
    let PassBuild {
      source, view, texture, ..
    } = build;

    std::thread::scope(|threads| {
      let cull = threads.spawn(move || StaticCullPass::new(source, view));
      let gbuffer = threads.spawn(move || StaticGBufferPass::new(source, view, texture));
      let quad_overdraw = threads.spawn(move || QuadOverdrawPass::new(source));
      let pyramid = threads.spawn(move || DepthPyramidPass::new(source));
      let grass = threads.spawn(move || GrassPass::new(source, view, texture));
      let grass_colours = threads.spawn(move || GrassColourPass::new(source, texture));
      let grass_slot_light = threads.spawn(move || GrassSlotLightPass::new(source, view));
      let ai_map = threads.spawn(move || AiMapPass::new(source, view));
      let calibration = threads.spawn(move || CalibrationPass::new(source, view));
      let helper_pick = threads.spawn(move || HelperPickPass::new(source, view));

      Ok(Self {
        cull: PassBuild::join(cull)?,
        gbuffer: PassBuild::join(gbuffer)?,
        quad_overdraw: PassBuild::join(quad_overdraw)?,
        pyramid: PassBuild::join(pyramid)?,
        grass: PassBuild::join(grass)?,
        grass_colours: PassBuild::join(grass_colours)?,
        grass_slot_light: PassBuild::join(grass_slot_light)?,
        ai_map: PassBuild::join(ai_map)?,
        calibration: PassBuild::join(calibration)?,
        helper_pick: PassBuild::join(helper_pick)?,
      })
    })
  }

  /// Rebuilds the pipelines a shader reload made stale, each pass keeping its last good ones where a rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    self.cull.refresh(source);
    self.gbuffer.refresh(source);
    self.quad_overdraw.refresh(source);
    self.pyramid.refresh(source);
    self.grass.refresh(source);
    self.grass_colours.refresh(source);
    self.grass_slot_light.refresh(source);
    self.ai_map.refresh(source);
    self.calibration.refresh(source);
    self.helper_pick.refresh(source);
  }

  /// Declares the generated WGSL its passes draw with: the structs their uniforms and storage share and each module's
  /// bindings.
  ///
  /// # Errors
  ///
  /// Returns an error when passes sharing a module declare one of its bindings otherwise.
  #[cfg(test)]
  pub(crate) fn declare_shaders(modules: &mut GeneratedModules) -> XrfResult<()> {
    use crate::feature::scene::ai_map::ai_map_parameters::AiMapParameters;
    use crate::feature::scene::ai_map::ai_map_uniform::AiMapUniform;
    use crate::feature::scene::calibration::calibration_parameters::CalibrationParameters;
    use crate::feature::scene::calibration::calibration_uniform::CalibrationUniform;
    use crate::feature::scene::grass::build::grass_planting_parameters::GrassPlantingParameters;
    use crate::feature::scene::grass::build::grass_ring_parameters::GrassRingParameters;
    use crate::feature::scene::grass::build::grass_sort_parameters::GrassSortParameters;
    use crate::feature::scene::grass::cards::grass_card_draw::GrassCardDraw;
    use crate::feature::scene::grass::cards::grass_card_shadow_parameters::GrassCardShadowParameters;
    use crate::feature::scene::grass::cards::grass_cards_parameters::GrassCardsParameters;
    use crate::feature::scene::grass::colour::grass_colour_parameters::GrassColourParameters;
    use crate::feature::scene::grass::draw::grass_draw_parameters::GrassDrawParameters;
    use crate::feature::scene::grass::draw::grass_occlusion_parameters::GrassOcclusionParameters;
    use crate::feature::scene::grass::draw::grass_wind_uniform::GrassWindUniform;
    use crate::feature::scene::grass::grass_uniform::GrassUniform;
    use crate::feature::scene::grass::level::grass_model_record::GrassModelRecord;
    use crate::feature::scene::grass::slots::grass_slot_light_parameters::GrassSlotLightParameters;
    use crate::feature::scene::grass::slots::grass_slot_light_uniform::GrassSlotLightUniform;
    use crate::feature::scene::grass::trace::trace_grass_uniform::TraceGrassUniform;
    use crate::feature::scene::pyramid::cover_pyramid_depth_parameters::CoverPyramidDepthParameters;
    use crate::feature::scene::pyramid::cover_pyramid_level_parameters::CoverPyramidLevelParameters;
    use crate::feature::scene::pyramid::pyramid_depth_parameters::PyramidDepthParameters;
    use crate::feature::scene::pyramid::pyramid_level_parameters::PyramidLevelParameters;
    use crate::feature::scene::quad_overdraw::quad_overdraw_parameters::QuadOverdrawParameters;
    use crate::feature::scene::statics::cull::shadow_cull_parameters::ShadowCullParameters;
    use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
    use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
    use crate::feature::scene::statics::draw::static_impostor_parameters::StaticImpostorParameters;

    modules
      .declare::<GrassModelRecord>()
      .declare::<GrassUniform>()
      .declare::<GrassWindUniform>()
      .declare::<GrassCardDraw>()
      .declare::<TraceGrassUniform>()
      .declare::<GrassSlotLightUniform>()
      .declare::<AiMapUniform>()
      .declare::<CalibrationUniform>()
      .declare_held::<StaticCullParameters>()
      .declare_held::<ShadowCullParameters>()
      .declare_held::<StaticDrawParameters>()
      .declare_held::<StaticImpostorParameters>();
    modules
      .add::<GrassOcclusionParameters>("generated/grass/occlusion")?
      .add::<GrassRingParameters>("generated/grass/ring")?
      .add::<GrassPlantingParameters>("generated/grass/planting")?
      .add::<GrassSortParameters>("generated/grass/sort")?
      .add::<GrassCardsParameters>("generated/grass/cards")?
      .add::<GrassDrawParameters>("generated/grass/draw")?
      .add::<GrassCardShadowParameters>("generated/grass/card_shadow")?
      .add::<GrassColourParameters>("generated/grass/colours")?
      .add::<GrassSlotLightParameters>("generated/grass/slot_light")?
      .add::<AiMapParameters>("generated/ai_map/node_field")?
      .add::<CalibrationParameters>("generated/frame/calibration")?
      .add::<PyramidDepthParameters>("generated/frame/pyramid")?
      .add::<PyramidLevelParameters>("generated/frame/pyramid")?
      .add::<CoverPyramidDepthParameters>("generated/frame/pyramid")?
      .add::<CoverPyramidLevelParameters>("generated/frame/pyramid")?
      .add::<StaticCullParameters>("generated/static/cull")?
      .add::<ShadowCullParameters>("generated/static/cull")?
      .add::<StaticDrawParameters>("generated/static/draw")?
      .add::<StaticImpostorParameters>("generated/static/impostor")?
      .add::<QuadOverdrawParameters>("generated/frame/quad_overdraw")?;

    Ok(())
  }
}
