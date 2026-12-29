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
use crate::feature::image::resolve::temporal_jitter::TemporalJitter;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_fsr::TestFsr;
use crate::tests::support::test_upscaled_frame::TestUpscaledFrame;

fn get_ground(at: Vec2) -> f32 {
  TestUpscaledFrame::get_fine_wave(at) * 0.25
}

fn get_creature(at: Vec2) -> f32 {
  0.3 + 0.28 * (at.x * 2.6).sin() * (at.y * 1.9).cos()
}

#[test]
fn upscales_two_frames_without_a_validation_error() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let device: wgpu::Device = context.device.clone();
  let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut fsr: TestFsr = TestFsr::new(context, TestUpscaledFrame::QUALITY, |_| 0.0);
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

  for size in TestUpscaledFrame::UPSCALED {
    for view in [RenderDebugView::FsrMasks, RenderDebugView::FsrLumaInstability] {
      let Some(context) = create_test_context("to draw with") else {
        return;
      };
      let mut fsr: TestFsr = TestFsr::new(context, size, |_| 0.25);
      let mut previous: f32 = 1.0;

      fsr.frame.write_surface(30.0, 0.0);

      for (frame, exposure) in exposures.into_iter().enumerate() {
        fsr.frame.scene = Box::new(move |_| 0.25 * exposure);
        fsr.exposure_change = exposure / previous;
        fsr.draw(Some(view));
        previous = exposure;

        let shown: Vec<[u8; 4]> = fsr.read_debug_view();

        // The first frame has none before it to compare with.
        assert!(
          frame == 0 || shown.iter().all(|texel| texel[2] == 0),
          "{view:?} at frame {frame} from {size} texels"
        );
      }
    }
  }
}

#[test]
fn an_upscaled_fine_wave_keeps_more_contrast_than_its_neighbours_range_allows() {
  let resolve = |render: u32| {
    let mut fsr: TestFsr = TestFsr::new(
      create_test_context("to draw with")?,
      render,
      TestUpscaledFrame::get_fine_wave,
    );

    fsr.frame.write_surface(30.0, 0.0);

    for _ in 0..60 {
      fsr.draw(None);
    }

    Some(TestUpscaledFrame::get_wave_contrast(&fsr.read_image()))
  };
  let Some(native) = resolve(TestUpscaledFrame::DISPLAY) else {
    return;
  };
  let upscaled: f32 = resolve(TestUpscaledFrame::QUALITY).unwrap();

  // Held to its neighbours' range, the upscaled wave keeps 0.65.
  assert!(upscaled > 0.665, "upscaled {upscaled}");
  // Native stays held to it; past it the wave would keep 0.84.
  assert!(native < 0.77, "native {native}");
}

#[test]
fn an_image_upscaled_twice_gathers_the_detail_its_samples_land_on() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let mut fsr: TestFsr = TestFsr::new(
    context,
    TestUpscaledFrame::PERFORMANCE,
    TestUpscaledFrame::get_fine_wave,
  );
  let cycle: usize = TemporalJitter::get_phases(fsr.frame.get_ratio()) as usize;
  let mut contrast: f32 = 0.0;

  fsr.frame.write_surface(30.0, 0.0);

  for _ in 0..80 {
    fsr.draw(None);
  }

  // A frame's contrast swings with the jitter.
  for _ in 0..cycle {
    fsr.draw(None);
    contrast += TestUpscaledFrame::get_wave_contrast(&fsr.read_image()) / cycle as f32;
  }

  assert!((0.8..1.05).contains(&contrast), "contrast {contrast}");
}

#[test]
fn an_upscaled_surface_drops_its_light_as_its_lamp_goes_out() {
  for size in TestUpscaledFrame::UPSCALED {
    let Some(context) = create_test_context("to draw with") else {
      return;
    };
    let mut fsr: TestFsr = TestFsr::new(context, size, TestUpscaledFrame::get_fine_wave);

    fsr.frame.write_surface(30.0, 0.0);

    for _ in 0..80 {
      fsr.draw(None);
    }

    let before: f32 = fsr.read_image().iter().sum();

    fsr.frame.scene = Box::new(|at| TestUpscaledFrame::get_fine_wave(at) * 0.2);
    fsr.draw(None);

    let left: f32 = (fsr.read_image().iter().sum::<f32>() / before - 0.2) / 0.8;

    assert!(
      left < 0.35,
      "{left} of the light is left after a frame from {size} texels"
    );
  }
}

// It vanishes without moving, which the pass sees as a change of light alone, so Quality keeps some of it too.
#[test]
fn a_creature_that_vanishes_leaves_little_more_the_further_an_image_is_upscaled() {
  let resolve = |size: u32| {
    let mut fsr: TestFsr = TestFsr::new(create_test_context("to draw with")?, size, get_creature);
    let mut untouched: TestFsr = TestFsr::new(create_test_context("to draw with")?, size, get_ground);

    fsr.frame.write_surface(5.0, 0.0);
    untouched.frame.write_surface(30.0, 0.0);

    for _ in 0..80 {
      fsr.draw(None);
      untouched.draw(None);
    }

    let creature: f32 = fsr.read_image().iter().sum();

    fsr.frame.scene = Box::new(get_ground);
    fsr.frame.write_surface(30.0, 0.0);

    for _ in 0..4 {
      fsr.draw(None);
      untouched.draw(None);
    }

    // The uncovered ground is still gathering its detail, so what is left of the creature is told by its light.
    let ground: f32 = untouched.read_image().iter().sum();

    Some((fsr.read_image().iter().sum::<f32>() - ground) / (creature - ground))
  };
  let Some(quality) = resolve(TestUpscaledFrame::QUALITY) else {
    return;
  };

  for size in [TestUpscaledFrame::PERFORMANCE, TestUpscaledFrame::ULTRA_PERFORMANCE] {
    let left: f32 = resolve(size).unwrap();

    assert!(
      left < quality + 0.1 && left < 0.45,
      "{left} is left from {size} texels, {quality} at Quality"
    );
  }
}

#[test]
fn an_image_cut_to_another_scene_starts_as_a_new_one_does() {
  for size in TestUpscaledFrame::UPSCALED {
    let (Some(context), Some(new_context)) = (create_test_context("to draw with"), create_test_context("to draw with"))
    else {
      return;
    };
    let mut cut: TestFsr = TestFsr::new(context, size, get_creature);
    let mut new: TestFsr = TestFsr::new(new_context, size, TestUpscaledFrame::get_fine_wave);

    cut.frame.write_surface(30.0, 0.0);
    new.frame.write_surface(30.0, 0.0);

    // Whole jitter cycles, so both images start from the same place in one.
    for _ in 0..TemporalJitter::get_phases(cut.frame.get_ratio()) as usize * 2 {
      cut.draw(None);
    }

    cut.targets.frames.restart();
    cut.frame.scene = Box::new(TestUpscaledFrame::get_fine_wave);

    for frame in 0..6 {
      cut.draw(None);
      new.draw(None);

      let apart: f32 = cut
        .read_image()
        .iter()
        .zip(new.read_image())
        .map(|(cut, new)| (cut - new).abs())
        .fold(0.0, f32::max);

      assert!(apart < 0.01, "apart by {apart} in frame {frame} from {size} texels");
    }
  }
}

#[test]
fn the_edge_a_view_turns_to_holds_no_dark_pixels() {
  for size in TestUpscaledFrame::UPSCALED {
    let Some(context) = create_test_context("to draw with") else {
      return;
    };
    // No darker than 0.4 anywhere.
    let mut fsr: TestFsr = TestFsr::new(context, size, |at| 0.6 + 0.2 * (at.x * 2.6).sin() * (at.y * 1.9).cos());
    let mut darkest: f32 = f32::MAX;

    fsr.frame.write_surface(30.0, 40.0);

    for frame in 0..80 {
      fsr.draw(None);

      if frame >= 40 {
        darkest = fsr.read_image().into_iter().fold(darkest, f32::min);
      }
    }

    assert!(darkest > 0.35, "darkest {darkest} from {size} texels");
  }
}

// A covered surface keeps little history, and with none at all the image jumps with the jitter.
#[test]
fn an_upscaled_surface_behind_glass_keeps_some_history() {
  for size in TestUpscaledFrame::UPSCALED {
    let Some(context) = create_test_context("to draw with") else {
      return;
    };
    let mut fsr: TestFsr = TestFsr::new(context, size, TestUpscaledFrame::get_fine_wave);

    fsr.is_covered = true;
    fsr.frame.write_surface(30.0, 0.0);

    for _ in 0..40 {
      fsr.draw(Some(RenderDebugView::FsrFrameShare));
    }

    let share: f32 = fsr.read_frame_share();

    assert!(share < 0.7, "a frame gives {share} from {size} texels");
  }
}

#[test]
fn an_upscaled_flicker_is_watched_within_a_few_frames() {
  for size in TestUpscaledFrame::UPSCALED {
    let Some(context) = create_test_context("to draw with") else {
      return;
    };
    let mut fsr: TestFsr = TestFsr::new(context, size, TestUpscaledFrame::get_fine_wave);

    fsr.frame.write_surface(30.0, 0.0);

    for _ in 0..10 {
      fsr.draw(Some(RenderDebugView::FsrLumaInstability));
    }

    let shown: Vec<[u8; 4]> = fsr.read_debug_view();
    let watched: f32 = shown.iter().filter(|texel| texel[2] > 0).count() as f32 / shown.len() as f32;

    assert!(watched > 0.2, "{watched} of the image is watched from {size} texels");
  }
}

#[test]
fn a_lamp_leaves_no_dark_rim_on_the_surface_beside_it() {
  for size in TestUpscaledFrame::UPSCALED {
    let Some(context) = create_test_context("to draw with") else {
      return;
    };
    let mut fsr: TestFsr = TestFsr::new(context, size, |at| if at.x % 16.0 < 8.0 { 0.2 } else { 50.0 });

    fsr.frame.write_surface(30.0, 0.0);

    for _ in 0..40 {
      fsr.draw(None);
    }

    let darkest: f32 = fsr.read_image().into_iter().fold(f32::MAX, f32::min);

    assert!(darkest > 0.18, "darkest {darkest} from {size} texels");
  }
}

#[test]
fn an_upscaled_still_surface_keeps_its_detail_however_near() {
  let resolve = |distance: f32| {
    let mut fsr: TestFsr = TestFsr::new(create_test_context("to draw with")?, TestUpscaledFrame::QUALITY, |at| {
      0.4 + 0.3 * (at.x * 1.3).sin() * (at.y * 0.9).cos()
    });

    fsr.frame.write_surface(distance, 0.0);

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
    let mut fsr: TestFsr = TestFsr::new(create_test_context("to draw with")?, TestUpscaledFrame::QUALITY, |_| {
      0.25
    });

    fsr.frame.write_surface(30.0, velocity);

    for _ in 0..20 {
      fsr.draw(Some(RenderDebugView::FsrFrameShare));
    }

    Some(fsr.read_frame_share())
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
