use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec4};

use crate::contract::feature::image::display::render_image_corrections::RenderImageCorrections;
use crate::contract::feature::tracing::render_reflection_mode::RenderReflectionMode;
use crate::contract::feature::tracing::render_reflection_probe_resolution::RenderReflectionProbeResolution;
use crate::contract::feature::tracing::render_reflection_settings::RenderReflectionSettings;
use crate::contract::feature::tracing::render_trace_size::RenderTraceSize;
use crate::contract::view::output::render_debug_view::RenderDebugView;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::present::present_frame::PresentFrame;
use crate::feature::image::present::present_uniform::PresentUniform;
use crate::feature::tracing::reflections::history::reflection_history::ReflectionHistory;
use crate::feature::tracing::reflections::reflection_uniform::ReflectionUniform;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::tracing::reflections::trace::reflection_trace_frame::ReflectionTraceFrame;
use crate::feature::weather::sky::irradiance::sky_harmonics::SkyHarmonics;
use crate::lighting::unit::light_units::LightUnits;
use crate::lighting::weather::render_lighting::RenderLighting;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

fn screen_space() -> RenderReflectionSettings {
  RenderReflectionSettings {
    mode: RenderReflectionMode::ScreenSpace,
    ..RenderReflectionSettings::default()
  }
}

fn options_with(reflections: RenderReflectionSettings) -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.features.reflections = reflections;

  options
}

fn trace_of(reflections: RenderReflectionSettings) -> ReflectionTrace {
  ReflectionTrace::new(&options_with(reflections)).expect("Expect the settings to trace")
}

fn lighting_of(engine: XrayEngine) -> RenderLighting {
  RenderLighting {
    engine,
    ..RenderLighting::default()
  }
}

fn lighting_uniform(options: &RenderViewOptions, lighting: &RenderLighting) -> LightingUniform {
  LightingUniform::new(
    lighting,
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
fn traces_only_in_screen_space_with_an_intensity_and_a_distance() {
  let defaults: RenderReflectionSettings = RenderReflectionSettings::default();

  assert_eq!(defaults.mode, RenderReflectionMode::CubeMap);
  assert_eq!(defaults.intensity, 1.0);
  assert_eq!(defaults.distance, 150.0);
  assert_eq!((defaults.trace_size, defaults.steps), (RenderTraceSize::Half, 96));
  assert_eq!((defaults.trace_interval, defaults.water_steps), (2, 16));
  assert!(defaults.is_ray_budgeted && defaults.is_water_reflected && !defaults.is_dry_traced);
  assert_eq!(defaults.reach, 300.0);
  assert!(!defaults.is_drawn());
  assert!(screen_space().is_drawn());
  assert!(
    !RenderReflectionSettings {
      intensity: 0.0,
      ..screen_space()
    }
    .is_drawn()
  );
  assert!(
    !RenderReflectionSettings {
      distance: 0.0,
      ..screen_space()
    }
    .is_drawn()
  );
}

// Every pass is skipped while the engine's own reflections are asked for, unlit or in wireframe; either engine traces
// wet or dry.
#[test]
fn skips_every_pass_where_nothing_is_traced() {
  let traced: RenderViewOptions = options_with(screen_space());

  assert_eq!(
    ReflectionTrace::new(&options_with(RenderReflectionSettings::default())),
    None
  );
  assert_eq!(
    ReflectionTrace::new(&traced),
    Some(ReflectionTrace {
      trace_size: RenderTraceSize::Half,
      intensity: 1.0,
      sky_gain: 1.25,
      is_raw: false,
    })
  );

  let mut unlit: RenderViewOptions = traced.clone();

  unlit.mode.is_lit = false;

  assert_eq!(ReflectionTrace::new(&unlit), None);

  let mut wireframe: RenderViewOptions = traced;

  wireframe.mode.is_wireframe = true;

  assert_eq!(ReflectionTrace::new(&wireframe), None);
}

// Combine blends the reflections in only where they are traced, reads them at the size traced and scales the share
// by the intensity, on either engine, wet or dry, with the sky's highlights expanded as light by the settings' gain.
#[test]
fn blends_reflections_in_only_where_traced() {
  let vanilla: RenderLighting = lighting_of(XrayEngine::Vanilla);
  let ultra: RenderViewOptions = options_with(RenderReflectionSettings {
    trace_size: RenderTraceSize::Full,
    probe: RenderReflectionProbeResolution::R512,
    ..screen_space()
  });

  assert_eq!(
    lighting_uniform(&options_with(screen_space()), &vanilla).reflections,
    Vec4::new(1.0, 2.0, 1.0, 1.25)
  );
  assert_eq!(
    lighting_uniform(&ultra, &vanilla).reflections,
    Vec4::new(1.0, 1.0, 1.0, 1.25)
  );
  assert_eq!(
    lighting_uniform(&options_with(screen_space()), &lighting_of(XrayEngine::Extended)).reflections,
    Vec4::new(1.0, 2.0, 1.0, 1.25)
  );
  assert_eq!(
    lighting_uniform(
      &options_with(RenderReflectionSettings {
        intensity: 2.5,
        ..screen_space()
      }),
      &vanilla
    )
    .reflections,
    Vec4::new(1.0, 2.0, 2.5, 1.25)
  );
  assert_eq!(
    lighting_uniform(&options_with(RenderReflectionSettings::default()), &vanilla).reflections,
    Vec4::ZERO
  );

  let present = |ratio: Option<u32>| {
    PresentUniform::new(
      PresentFrame {
        view: RenderDebugView::Reflections,
        reflection_ratio: ratio,
        ..PresentFrame::default()
      },
      &RenderImageCorrections::default(),
    )
  };

  assert_eq!(present(Some(2)).is_reflected, 1);
  assert_eq!(present(Some(2)).reflection_ratio, 2.0);
  assert_eq!(present(None).is_reflected, 0);
}

// The explicit parameters are held to their ranges, and the trace size halves the frame or keeps it.
#[test]
fn holds_the_parameters_to_their_ranges() {
  let wild: RenderReflectionSettings = RenderReflectionSettings {
    steps: 1000,
    water_steps: 0,
    trace_interval: 0,
    ..screen_space()
  };

  assert_eq!(wild.get_steps(), RenderReflectionSettings::STEPS_RANGE.1);
  assert_eq!(wild.get_water_steps(), RenderReflectionSettings::WATER_STEPS_RANGE.0);
  assert_eq!(wild.get_trace_interval(), 1);
  assert_eq!(
    RenderReflectionSettings {
      trace_interval: 20,
      ..screen_space()
    }
    .get_trace_interval(),
    RenderReflectionSettings::TRACE_INTERVAL_MOST
  );
  assert_eq!(
    (RenderTraceSize::Half.get_ratio(), RenderTraceSize::Full.get_ratio()),
    (2, 1)
  );
}

// A dry level traces only what reflects more than a dielectric's 4%, unless dry surfaces are asked for; a wet one
// traces every surface showing more than 2%.
#[test]
fn leaves_dry_surfaces_untraced_unless_asked() {
  let settings: RenderReflectionSettings = screen_space();
  let floor = |settings: RenderReflectionSettings, is_wet: bool| {
    ReflectionUniform::new(
      &settings,
      trace_of(settings),
      ReflectionTraceFrame {
        can_trace: true,
        is_wet,
        ..ReflectionTraceFrame::default()
      },
    )
    .trace_floor
  };

  assert_eq!(floor(settings, false), ReflectionUniform::DRY_TRACE_FLOOR);
  assert_eq!(floor(settings, true), ReflectionUniform::TRACE_FLOOR);
  assert_eq!(
    floor(
      RenderReflectionSettings {
        is_dry_traced: true,
        ..settings
      },
      false
    ),
    ReflectionUniform::TRACE_FLOOR
  );
}

#[test]
fn writes_the_settings_the_trace_reads() {
  let high: ReflectionUniform = ReflectionUniform::new(
    &screen_space(),
    trace_of(screen_space()),
    ReflectionTraceFrame {
      frame: 7,
      has_history: true,
      has_source: true,
      can_trace: true,
      is_wet: false,
    },
  );

  assert_eq!(high.crossings, RenderReflectionSettings::STEPS);
  assert_eq!(high.frame, 7);
  assert_eq!(high.ratio, 2.0);
  assert_eq!(high.has_history, 1.0);
  assert_eq!(high.has_source, 1.0);
  assert_eq!(high.distance, 150.0);
  assert_eq!(high.is_traced, 0.0, "tracing is opted into");
  assert_eq!(high.trace_interleave, 2);

  let ultra_settings: RenderReflectionSettings = RenderReflectionSettings {
    intensity: 3.0,
    trace_size: RenderTraceSize::Full,
    probe: RenderReflectionProbeResolution::R512,
    is_traced: true,
    trace_interval: 1,
    ..screen_space()
  };
  let ultra: ReflectionUniform = ReflectionUniform::new(
    &ultra_settings,
    trace_of(ultra_settings),
    ReflectionTraceFrame {
      can_trace: true,
      ..ReflectionTraceFrame::default()
    },
  );

  assert_eq!(ultra.intensity, 3.0);
  assert_eq!(ultra.ratio, 1.0);
  assert_eq!(ultra.has_history, 0.0);
  assert_eq!(ultra.has_source, 0.0);
  assert_eq!((ultra.is_traced, ultra.trace_interleave), (1.0, 1));

  let asked: RenderReflectionSettings = RenderReflectionSettings {
    is_traced: true,
    ..screen_space()
  };

  assert_eq!(
    ReflectionUniform::new(&asked, trace_of(asked), ReflectionTraceFrame::default()).is_traced,
    0.0,
    "a device without ray queries traces nothing, asked or not"
  );
}

// Past 2²⁴ frames (under three days at 60 Hz) the frame count times the R2 steps in `f32` has no fraction left.
#[test]
fn turns_the_noise_each_frame_however_long_the_view_runs() {
  let noise = |frame: u32| {
    let uniform: ReflectionUniform = ReflectionUniform::new(
      &screen_space(),
      trace_of(screen_space()),
      ReflectionTraceFrame {
        frame,
        ..ReflectionTraceFrame::default()
      },
    );

    [uniform.noise_x, uniform.noise_y]
  };

  for frame in [1_000, 1 << 24, (1 << 24) + 1, u32::MAX] {
    let [x, y] = noise(frame);

    assert!((0.0..1.0).contains(&x) && (0.0..1.0).contains(&y), "{frame}: {x}, {y}");
    assert_ne!(noise(frame), noise(frame.wrapping_add(1)), "{frame}");
  }
}

// Taken raw under DLSS ray reconstruction, every pixel traces every frame at the frame's own size, whatever the size
// and interval asked; the settings' steps and distance still hold.
#[test]
fn traces_every_pixel_every_frame_taken_raw() {
  let settings: RenderReflectionSettings = RenderReflectionSettings {
    is_traced: true,
    trace_interval: 8,
    ..screen_space()
  };
  let raw: ReflectionTrace = trace_of(settings).with_raw(true);
  let uniform: ReflectionUniform = ReflectionUniform::new(
    &settings,
    raw,
    ReflectionTraceFrame {
      frame: 3,
      has_source: true,
      can_trace: true,
      ..ReflectionTraceFrame::default()
    },
  );

  assert_eq!(trace_of(settings).get_ratio(), 2);
  assert_eq!(raw.get_ratio(), 1);
  assert_eq!((uniform.ratio, uniform.trace_interleave), (1.0, 1));
  assert_eq!(uniform.crossings, RenderReflectionSettings::STEPS);
  assert_eq!(uniform.distance, 150.0);
  assert_eq!(trace_of(settings).with_raw(false), trace_of(settings));
}

// A raw trace's list holds half its pixels at the least and grows at once past what its frames asked, in whole steps,
// to a ray a pixel at most; it shrinks only once what they ask falls to half its room.
#[test]
fn sizes_a_raw_lists_room_to_what_its_frames_ask() {
  let traced: u32 = 2869 * 1484;
  let least: u32 = traced.div_ceil(ReflectionHistory::RAW_REQUEST_SHARE);

  assert_eq!(ReflectionHistory::get_raw_capacity(traced, least, 0), least);

  let grown: u32 = ReflectionHistory::get_raw_capacity(traced, least, traced * 2 / 3);

  assert!((grown > traced * 2 / 3 && grown.is_multiple_of(65_536)) || grown == traced);
  assert!(grown <= traced);
  assert_eq!(ReflectionHistory::get_raw_capacity(traced, grown, traced / 2), grown);
  assert_eq!(ReflectionHistory::get_raw_capacity(traced, grown, traced * 2), traced);
  assert_eq!(ReflectionHistory::get_raw_capacity(traced, traced, 1000), least);
}
