use xrf_math::glam::{Mat4, Vec4};

use crate::context::gpu_tracing::GpuTracing;
use crate::contract::feature::lighting::ambient_occlusion::render_ambient_occlusion_method::RenderAmbientOcclusionMethod;
use crate::contract::feature::lighting::ambient_occlusion::render_ambient_occlusion_settings::RenderAmbientOcclusionSettings;
use crate::contract::feature::lighting::render_indirect_light_mode::RenderIndirectLightMode;
use crate::contract::feature::lighting::render_indirect_light_settings::RenderIndirectLightSettings;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::lighting::bitmask::bitmask_search::BitmaskSearch;
use crate::feature::lighting::bitmask::vbao::vbao_frame::VbaoFrame;
use crate::feature::lighting::bitmask::vbao::vbao_light::VbaoLight;
use crate::feature::lighting::bitmask::vbao::vbao_uniform::VbaoUniform;
use crate::feature::weather::sky::irradiance::sky_harmonics::SkyHarmonics;
use crate::lighting::unit::light_units::LightUnits;
use crate::lighting::weather::render_lighting::RenderLighting;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

fn screen_space() -> RenderIndirectLightSettings {
  RenderIndirectLightSettings {
    mode: RenderIndirectLightMode::ScreenSpace,
    ..RenderIndirectLightSettings::default()
  }
}

fn options_with(method: RenderAmbientOcclusionMethod, indirect: RenderIndirectLightSettings) -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.features.ambient_occlusion.method = method;
  options.features.indirect_light = indirect;

  options
}

fn lighting_with(options: &RenderViewOptions) -> LightingUniform {
  LightingUniform::new(
    &RenderLighting::default(),
    Mat4::IDENTITY,
    options,
    &LightingFrame {
      exposure: ExposureDecisions::default(),
      display: Vec4::ZERO,
      light_units: LightUnits::NONE,
      daylight: None,
      sky_blend: 0.0,
      is_irradiance_up: false,
      cloud_drift: Vec4::ZERO,
      sun_sprite: Vec4::ZERO,
      sky_harmonics: SkyHarmonics::default(),
    },
  )
}

#[test]
fn gathers_only_in_screen_space_with_an_intensity() {
  assert_eq!(
    RenderIndirectLightSettings::default().mode,
    RenderIndirectLightMode::Ambient
  );
  assert_eq!(RenderIndirectLightSettings::default().intensity, 1.0);
  assert!(!RenderIndirectLightSettings::default().is_drawn());
  assert!(screen_space().is_drawn());
  assert!(
    !RenderIndirectLightSettings {
      intensity: 0.0,
      ..screen_space()
    }
    .is_drawn()
  );
}

// VBAO and the indirect light share one search; GTAO or no occlusion leaves the light a search of its own; nothing
// searches while neither is asked for, unlit or in wireframe.
#[test]
fn searches_once_for_whatever_the_bitmask_yields() {
  let engine: RenderIndirectLightSettings = RenderIndirectLightSettings::default();
  let search = |options: &RenderViewOptions| BitmaskSearch::new(options, GpuTracing::Available);
  let shared: RenderViewOptions = options_with(RenderAmbientOcclusionMethod::Vbao, screen_space());

  assert_eq!(search(&options_with(RenderAmbientOcclusionMethod::Gtao, engine)), None);
  assert_eq!(
    search(&options_with(RenderAmbientOcclusionMethod::Vbao, engine)),
    Some(BitmaskSearch {
      is_occluding: true,
      is_lit: false,
      is_traced: false
    })
  );
  assert_eq!(
    search(&options_with(RenderAmbientOcclusionMethod::Gtao, screen_space())),
    Some(BitmaskSearch {
      is_occluding: false,
      is_lit: true,
      is_traced: false
    })
  );
  assert_eq!(
    search(&shared),
    Some(BitmaskSearch {
      is_occluding: true,
      is_lit: true,
      is_traced: false
    })
  );
  assert_eq!(search(&shared).map(|it| it.get_names().search), Some("vbao + indirect"));

  // The steps past the occlusion's radius are held to their range, never none.
  let steps = |steps: u32| {
    RenderIndirectLightSettings {
      steps,
      ..RenderIndirectLightSettings::default()
    }
    .get_steps()
  };

  assert_eq!((steps(0), steps(100)), RenderIndirectLightSettings::STEPS_RANGE);

  let mut unoccluded: RenderViewOptions = shared.clone();

  unoccluded.features.ambient_occlusion = RenderAmbientOcclusionSettings {
    is_enabled: false,
    ..unoccluded.features.ambient_occlusion
  };

  assert_eq!(
    search(&unoccluded),
    Some(BitmaskSearch {
      is_occluding: false,
      is_lit: true,
      is_traced: false
    })
  );
  assert_eq!(
    search(&unoccluded).map(|it| it.get_names().search),
    Some("indirect light")
  );

  let mut unlit: RenderViewOptions = shared.clone();

  unlit.mode.is_lit = false;

  assert_eq!(search(&unlit), None);

  // RTAO traces the occlusion where the GPU traces rays, the search gathering the light beside it; VBAO's search finds
  // it where the GPU does not.
  let traced: RenderViewOptions = options_with(RenderAmbientOcclusionMethod::Rtao, screen_space());

  assert_eq!(
    search(&traced),
    Some(BitmaskSearch {
      is_occluding: true,
      is_lit: true,
      is_traced: true
    })
  );
  assert_eq!(
    search(&traced).map(|it| it.get_names().accumulate),
    Some("rtao + indirect accumulate")
  );
  assert_eq!(
    BitmaskSearch::new(&traced, GpuTracing::Unavailable),
    Some(BitmaskSearch {
      is_occluding: true,
      is_lit: true,
      is_traced: false
    })
  );

  let mut wireframe: RenderViewOptions = shared;

  wireframe.mode.is_wireframe = true;

  assert_eq!(search(&wireframe), None);
}

// Combine adds the light only where it is gathered.
#[test]
fn adds_the_light_only_where_it_is_gathered() {
  let mut options: RenderViewOptions = options_with(RenderAmbientOcclusionMethod::Gtao, screen_space());

  assert_eq!(lighting_with(&options).indirect.x, 1.0);

  options.mode.is_wireframe = true;

  assert_eq!(lighting_with(&options).indirect.x, 0.0);

  options.mode.is_wireframe = false;
  options.features.indirect_light = RenderIndirectLightSettings::default();

  assert_eq!(lighting_with(&options).indirect.x, 0.0);
}

// The light's history is carried only beside the occlusion's, and only while frames are gathered.
#[test]
fn carries_the_light_only_with_the_search_history() {
  let settings: RenderAmbientOcclusionSettings = RenderAmbientOcclusionSettings::default();
  let carried: VbaoFrame = VbaoFrame {
    projection: Mat4::IDENTITY,
    size: (800, 600),
    frame: 0,
    has_history: true,
    has_light_history: true,
  };
  let light = |intensity: f32, radius: f32| VbaoLight {
    intensity,
    radius,
    steps: 2,
  };
  let uniform = |frame: VbaoFrame| VbaoUniform::new(&settings, light(1.5, 3.0), frame);

  assert_eq!(uniform(carried).has_light_history, 1.0);
  assert_eq!(
    uniform(VbaoFrame {
      has_history: false,
      ..carried
    })
    .has_light_history,
    0.0
  );
  assert_eq!(
    uniform(VbaoFrame {
      has_light_history: false,
      ..carried
    })
    .has_light_history,
    0.0
  );
  assert_eq!(uniform(carried).intensity, 1.5);
  assert_eq!(uniform(carried).light_radius, 3.0);
  assert_eq!(
    VbaoUniform::new(&settings, light(1.0, 0.5), carried).light_radius,
    settings.radius
  );
  assert_eq!(VbaoUniform::new(&settings, light(-1.0, 0.5), carried).intensity, 0.0);
}
