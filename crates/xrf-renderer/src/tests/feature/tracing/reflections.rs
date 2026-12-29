use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec4};
use xrf_renderer_contract::{
  RenderDebugView, RenderImageCorrections, RenderLighting, RenderReflectionMode, RenderReflectionProbeResolution,
  RenderReflectionSettings, RenderTraceSize, RenderViewOptions,
};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::present::present_frame::PresentFrame;
use crate::feature::image::present::present_uniform::PresentUniform;
use crate::feature::tracing::reflections::history::reflection_history::ReflectionHistory;
use crate::feature::tracing::reflections::reflection_uniform::ReflectionUniform;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::tracing::reflections::trace::reflection_trace_frame::ReflectionTraceFrame;
use crate::feature::view::frame_lighting::lighting_frame::LightingFrame;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::lighting::unit::light_units::LightUnits;
use crate::tests::shader::gpu_probe::run_gpu_probe;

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
    },
  )
}

// Every pass is skipped under the engine's own reflections, unlit or in wireframe; either trace runs wet or dry.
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

// Combine blends the reflections only where they are traced, reads them at the traced size and scales them by the
// intensity, with the sky's highlights expanded by the settings' gain.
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

// A dry level traces only surfaces reflecting more than a dielectric's 4%, unless dry surfaces are asked for; a wet one
// traces those showing more than 2%.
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

// Under DLSS ray reconstruction every pixel traces every frame at the frame's size, whatever the size and interval
// settings; the steps and distance still apply.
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

// A raw trace's list holds at least half its pixels, grows at once in whole steps up to a ray a pixel, and shrinks only
// once half its room would do.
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

// Only the sky in a puddle is taken anew: what a ray met keeps its colour however far it is, and so does rough ground
// whose last ray met nothing, since its colour averages all its rays.
#[test]
fn renews_only_the_sky_in_a_puddle() {
  // Each case: the reflected length as a share of a missed ray's, and the share a puddle covers.
  let cases: [(Vec4, Vec4); 5] = [(1.0, 1.0), (0.02, 1.0), (0.0, 1.0), (1.0, 0.0), (1.0, 0.2)]
    .map(|(reach, puddle)| (Vec4::new(reach, puddle, 0.0, 0.0), Vec4::ZERO));
  let Some(answers) = run_gpu_probe(
    "frame/reflections",
    "answer = vec3<f32>(f32(is_mirrored_sky(first.x * MISSED_LENGTH, first.y)));",
    &cases,
  ) else {
    return;
  };

  assert_eq!(
    answers.iter().map(|answer| answer.x).collect::<Vec<f32>>(),
    [1.0, 0.0, 0.0, 0.0, 0.0]
  );
}

// A shore's reflection never trails over its puddle, nor the puddle's over the shore, while a puddle's own shallow rim
// and dry ground keep theirs.
#[test]
fn tells_a_puddle_from_its_shore() {
  // Each case: the share the puddle covered in the last frame, and the share it covers now.
  let cases: [(Vec4, Vec4); 5] = [(0.0, 1.0), (1.0, 0.0), (0.9, 1.0), (0.0, 0.0), (0.1, 0.2)]
    .map(|(before, now)| (Vec4::new(before, now, 0.0, 0.0), Vec4::ZERO));
  let Some(answers) = run_gpu_probe(
    "frame/reflections",
    "answer = vec3<f32>(f32(is_same_puddle(vec4<f32>(3.0, 1.0, 9.0, first.x), first.y)));",
    &cases,
  ) else {
    return;
  };

  assert_eq!(
    answers.iter().map(|answer| answer.x).collect::<Vec<f32>>(),
    [0.0, 0.0, 1.0, 1.0, 1.0]
  );
}
