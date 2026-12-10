use crate::feature::tracing::render_reflection_mode::RenderReflectionMode;
use crate::feature::tracing::render_reflection_settings::RenderReflectionSettings;
use crate::feature::tracing::render_trace_size::RenderTraceSize;

fn screen_space() -> RenderReflectionSettings {
  RenderReflectionSettings {
    mode: RenderReflectionMode::ScreenSpace,
    ..RenderReflectionSettings::default()
  }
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
