use xrf_math::glam::Vec2;
use xrf_renderer_scene::fixtures::test_context::create_test_context;

use crate::feature::image::resolve::temporal_jitter::TemporalJitter;
use crate::tests::support::test_random::TestRandom;
use crate::tests::support::test_temporal::TestTemporal;
use crate::tests::support::test_upscaled_frame::TestUpscaledFrame;

/// Frames in which an image settles.
const SETTLED: usize = 80;

// The mean over a whole jitter cycle, since a frame's own contrast swings with its samples' places.
fn resolve_wave(size: u32, is_covered: bool) -> Option<f32> {
  let mut temporal: TestTemporal = TestTemporal::new(
    create_test_context("to draw with")?,
    size,
    TestUpscaledFrame::get_fine_wave,
  );
  let cycle: usize = TemporalJitter::get_phases(temporal.frame.get_ratio()) as usize;
  let mut contrast: f32 = 0.0;

  temporal.is_covered = is_covered;
  temporal.frame.write_surface(30.0, 0.0);

  for frame in 0..SETTLED + cycle {
    temporal.draw();

    if frame >= SETTLED {
      contrast += TestUpscaledFrame::get_wave_contrast(&temporal.read_image());
    }
  }

  Some(contrast / cycle as f32)
}

#[test]
fn an_upscaled_surface_at_rest_gathers_the_detail_its_samples_land_on() {
  for (size, least) in [
    (TestUpscaledFrame::QUALITY, 0.71),
    (TestUpscaledFrame::PERFORMANCE, 0.81),
  ] {
    let Some(contrast) = resolve_wave(size, false) else {
      return;
    };

    assert!(contrast > least, "contrast {contrast} from {size} texels");
  }
}

// A covered pixel's history counts for little, so this frame alone has to hold a smooth image.
#[test]
fn an_upscaled_surface_behind_glass_stays_smooth() {
  for size in [TestUpscaledFrame::QUALITY, TestUpscaledFrame::PERFORMANCE] {
    let Some(contrast) = resolve_wave(size, true) else {
      return;
    };

    assert!(contrast < 0.55, "contrast {contrast} from {size} texels");
  }
}

#[test]
fn an_upscaled_surface_at_rest_drops_its_light_as_its_lamp_goes_out() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let mut random: TestRandom = TestRandom::new(7);
  let greys: Vec<f32> = (0..TestUpscaledFrame::QUALITY.pow(2) as usize)
    .map(|_| 0.15 + random.next(1000) as f32 / 2000.0)
    .collect();
  let lit = move |at: Vec2| {
    let texel: Vec2 = at
      .floor()
      .clamp(Vec2::ZERO, Vec2::splat(TestUpscaledFrame::QUALITY as f32 - 1.0));

    greys[texel.y as usize * TestUpscaledFrame::QUALITY as usize + texel.x as usize]
  };
  let mut temporal: TestTemporal = TestTemporal::new(context, TestUpscaledFrame::QUALITY, lit.clone());

  temporal.frame.write_surface(30.0, 0.0);

  for _ in 0..SETTLED {
    temporal.draw();
  }

  let before: f32 = temporal.read_image().iter().sum();

  temporal.frame.scene = Box::new(move |at| lit(at) * 0.2);
  temporal.draw();

  let left: f32 = (temporal.read_image().iter().sum::<f32>() / before - 0.2) / 0.8;

  assert!(left < 0.3, "{left} of the light is left after a frame");
}
