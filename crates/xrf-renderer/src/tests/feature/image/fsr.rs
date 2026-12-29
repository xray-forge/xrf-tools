use std::f32::consts::TAU;

use xrf_math::glam::{Mat4, Vec2, Vec3};
use xrf_renderer_contract::{CameraView, RenderDebugView};
use xrf_renderer_core::PassParameters;

use crate::feature::image::resolve::fsr::accumulation::fsr_accumulate_parameters::FsrAccumulateParameters;
use crate::feature::image::resolve::fsr::accumulation::fsr_debug_view_parameters::FsrDebugViewParameters;
use crate::feature::image::resolve::fsr::accumulation::fsr_luma_instability_parameters::FsrLumaInstabilityParameters;
use crate::feature::image::resolve::fsr::accumulation::fsr_prepare_reactivity_parameters::FsrPrepareReactivityParameters;
use crate::feature::image::resolve::fsr::accumulation::fsr_reactive_parameters::FsrReactiveParameters;
use crate::feature::image::resolve::fsr::fsr_dispatch::FsrDispatch;
use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
use crate::feature::image::resolve::fsr::inputs::fsr_downsample_parameters::FsrDownsampleParameters;
use crate::feature::image::resolve::fsr::inputs::fsr_prepare_inputs_parameters::FsrPrepareInputsParameters;
use crate::feature::image::resolve::fsr::inputs::fsr_reconstruct_parameters::FsrReconstructParameters;
use crate::feature::image::resolve::fsr::inputs::fsr_shading_change_parameters::FsrShadingChangeParameters;
use crate::feature::image::resolve::fsr::inputs::fsr_shading_pyramid_parameters::FsrShadingPyramidParameters;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_fsr::TestFsr;

/// Drawn texels a side that the test display upscales 1.5 times.
const QUALITY: u32 = TestFsr::DISPLAY * 2 / 3;

#[test]
fn upscales_two_frames_without_a_validation_error() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let device: wgpu::Device = context.device.clone();
  let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut fsr: TestFsr = TestFsr::new(context, QUALITY, |_| 0.0);
  let views: [Option<RenderDebugView>; 6] = [
    None,
    Some(RenderDebugView::FsrMasks),
    Some(RenderDebugView::FsrHistoryTrust),
    Some(RenderDebugView::FsrLocks),
    Some(RenderDebugView::FsrLumaInstability),
    Some(RenderDebugView::FsrFrameShare),
  ];

  for view in views {
    fsr.draw(view);
  }

  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
  assert_eq!(fsr.targets.frames.get_frame(), 6);
  assert_eq!(
    fsr.targets.shading_pyramid.each_ref().map(|level| level.get_size()),
    [(64, 64), (32, 32), (16, 16)]
  );
}

#[test]
fn a_change_of_exposure_is_no_change_of_shading() {
  // Trusted first; then two rises and a fall back, whose lumas return to an earlier frame's unless rescaled.
  let exposures: [f32; 9] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 8.0, 1.0];

  for view in [RenderDebugView::FsrMasks, RenderDebugView::FsrLumaInstability] {
    let Some(context) = create_test_context("to draw with") else {
      return;
    };
    let mut fsr: TestFsr = TestFsr::new(context, QUALITY, |_| 0.25);
    let mut previous: f32 = 1.0;

    fsr.write_surface(30.0, 0.0);

    for (frame, exposure) in exposures.into_iter().enumerate() {
      fsr.scene = Box::new(move |_| 0.25 * exposure);
      fsr.exposure_change = exposure / previous;
      fsr.draw(Some(view));
      previous = exposure;

      let shown: Vec<[u8; 4]> = fsr.read_debug_view();

      // The first frame has none before it to compare with.
      assert!(
        frame == 0 || shown.iter().all(|texel| texel[2] == 0),
        "{view:?} at frame {frame}"
      );
    }
  }
}

#[test]
fn an_upscaled_fine_wave_keeps_more_contrast_than_its_neighbours_range_allows() {
  let resolve = |render: u32| {
    let mut fsr: TestFsr = TestFsr::new(create_test_context("to draw with")?, render, |at| {
      0.4 + 0.2 * (at.x * TAU / 2.4).sin()
    });

    fsr.write_surface(30.0, 0.0);

    for _ in 0..60 {
      fsr.draw(None);
    }

    let image: Vec<f32> = fsr.read_image();
    let variance: f32 = image.iter().map(|grey| (grey - 0.4).powi(2)).sum::<f32>() / image.len() as f32;

    // The wave's own variance is half the square of its height.
    Some((variance / 0.02).sqrt())
  };
  let Some(native) = resolve(TestFsr::DISPLAY) else {
    return;
  };
  let upscaled: f32 = resolve(QUALITY).unwrap();

  // Held to its neighbours' range, the upscaled wave keeps 0.65.
  assert!(upscaled > 0.665, "upscaled {upscaled}");
  // Native stays held to it; past it the wave would keep 0.84.
  assert!(native < 0.77, "native {native}");
}

#[test]
fn a_lamp_leaves_no_dark_rim_on_the_surface_beside_it() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let mut fsr: TestFsr = TestFsr::new(context, QUALITY, |at| if at.x % 32.0 < 16.0 { 0.2 } else { 50.0 });

  fsr.write_surface(30.0, 0.0);

  for _ in 0..40 {
    fsr.draw(None);
  }

  let darkest: f32 = fsr.read_image().into_iter().fold(f32::MAX, f32::min);

  assert!(darkest > 0.18, "darkest {darkest}");
}

#[test]
fn an_upscaled_still_surface_keeps_its_detail_however_near() {
  let resolve = |distance: f32| {
    let mut fsr: TestFsr = TestFsr::new(create_test_context("to draw with")?, QUALITY, |at| {
      0.4 + 0.3 * (at.x * 1.3).sin() * (at.y * 0.9).cos()
    });

    fsr.write_surface(distance, 0.0);

    for _ in 0..40 {
      fsr.draw(None);
    }

    Some(fsr.read_image())
  };
  let Some(near) = resolve(1.5) else {
    return;
  };
  let far: Vec<f32> = resolve(30.0).unwrap();
  let furthest: f32 = near
    .iter()
    .zip(&far)
    .map(|(near, far)| (near - far).abs())
    .fold(0.0, f32::max);

  assert!(furthest < 0.01, "apart by {furthest}");
}

#[test]
fn an_upscaled_swaying_surface_takes_more_of_each_frame() {
  let resolve = |velocity: f32| {
    let mut fsr: TestFsr = TestFsr::new(create_test_context("to draw with")?, QUALITY, |_| 0.25);

    fsr.write_surface(30.0, velocity);

    for _ in 0..20 {
      fsr.draw(Some(RenderDebugView::FsrFrameShare));
    }

    let shown: Vec<[u8; 4]> = fsr.read_debug_view();

    // The view shows the share's square root.
    Some(
      shown
        .iter()
        .map(|texel| (f32::from(texel[0]) / 255.0).powi(2))
        .sum::<f32>()
        / shown.len() as f32,
    )
  };
  let Some(still) = resolve(0.0) else {
    return;
  };
  let swaying: f32 = resolve(0.12).unwrap();

  assert!(swaying > still * 2.0, "still {still}, swaying {swaying}");
}

/// Reversed device depth to view depth is `y / (d - x)`.
#[test]
fn reads_view_depth_back_from_reversed_device_depth() {
  let view: CameraView = CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.5, 100.0);
  let constants: FsrUniform = FsrUniform::new(
    FsrDispatch {
      render: (51, 50),
      display: (100, 100),
      jitter: Vec2::new(0.25, -0.25),
      previous_jitter: Vec2::new(-0.5, 0.5),
      phases: 32,
      frame_index: 3,
      is_hdr: false,
    },
    &view,
  );
  let to_view = |depth: f32| constants.device_to_view.y / (depth - constants.device_to_view.x);

  assert!((to_view(1.0) - 0.5).abs() < 1e-3);
  assert!((to_view(0.0) - 100.0).abs() < 1e-2);
  assert_eq!(constants.jitter, Vec2::new(-0.25, 0.25));
  assert_eq!(constants.previous_jitter, Vec2::new(0.5, -0.5));
  assert_eq!(constants.downscale, Vec2::new(0.51, 0.5));
  assert_eq!(constants.shading_size, Vec2::new(25.0, 25.0));
  assert_eq!(constants.frame_index, 3.0);
}

/// FSR's stages share their modules' declarations (`common` binds the uniform, `nearest` the depth and motion), so each
/// stage's parameters must declare every binding of its module.
#[test]
fn every_stage_declares_its_parameters_as_its_module_does() {
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let stages: [(&str, String); 10] = [
    ("frame/fsr/reconstruct", FsrReconstructParameters::get_wgsl_bindings()),
    (
      "frame/fsr/prepare_inputs",
      FsrPrepareInputsParameters::get_wgsl_bindings(),
    ),
    ("frame/fsr/downsample", FsrDownsampleParameters::get_wgsl_bindings()),
    (
      "frame/fsr/shading_pyramid",
      FsrShadingPyramidParameters::get_wgsl_bindings(),
    ),
    (
      "frame/fsr/shading_change",
      FsrShadingChangeParameters::get_wgsl_bindings(),
    ),
    ("frame/fsr/reactive", FsrReactiveParameters::get_wgsl_bindings()),
    (
      "frame/fsr/prepare_reactivity",
      FsrPrepareReactivityParameters::get_wgsl_bindings(),
    ),
    (
      "frame/fsr/luma_instability",
      FsrLumaInstabilityParameters::get_wgsl_bindings(),
    ),
    ("frame/fsr/accumulate", FsrAccumulateParameters::get_wgsl_bindings()),
    ("frame/fsr/debug_view", FsrDebugViewParameters::get_wgsl_bindings()),
  ];

  for (module, bindings) in stages {
    let source: String = shaders.compose(module).unwrap();

    for line in bindings.lines() {
      assert!(source.contains(line), "'{module}' does not declare '{line}'");
    }
  }
}
