use xrf_engine_target::XrayEngine;
use xrf_renderer_contract::RenderWetSurfaces;

/// Imports how the rain wets the surfaces of a level, as each engine's `rain_patch_normal` and `rain_apply_normal` do.
pub struct XrayWetSurfacesImport;

impl XrayWetSurfacesImport {
  /// Returns the wetting of `engine` with the textures `splash` (`s_water`) and `flow` (`s_waterFall`).
  pub fn import(splash: String, flow: String, engine: XrayEngine) -> RenderWetSurfaces {
    match engine {
      XrayEngine::Vanilla => RenderWetSurfaces {
        splash,
        flow,
        splash_rate: 3.0,
        flow_rate: 0.5,
        flow_strength: 0.3,
        normal_lift: 0.0,
        distance: 20.0,
        gloss_gain: 0.8,
        least_albedo: 0.5,
        albedo_gain: 0.0,
      },
      XrayEngine::Extended => RenderWetSurfaces {
        splash,
        flow,
        splash_rate: 1.0,
        flow_rate: 0.3,
        flow_strength: 0.4,
        normal_lift: 0.1,
        distance: 25.0,
        gloss_gain: 1.0,
        least_albedo: 0.0,
        albedo_gain: 0.5,
      },
    }
  }
}
