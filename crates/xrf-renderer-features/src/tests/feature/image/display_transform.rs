//! Display transforms and grading of linear lighting on the GPU against their published definitions (`display_curves`):
//! Khronos PBR Neutral's reference, three.js's AgX, and the extended Reinhard curve; also the anchors solved from them.

use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::luminance;
use xrf_renderer_scene::srgb_encoded;

use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::feature::image::present::display::display_curves::{agx, extended_reinhard, get_least_shown, pbr_neutral};
use crate::feature::image::present::display::display_mode::DisplayMode;
use crate::tests::shader::wgsl_probe::run_wgsl_probe;

fn graded(light: Vec3, contrast: f32, saturation: f32) -> Vec3 {
  let luminance_was: f32 = luminance(light).max(1e-6);
  let luminance_is: f32 = 0.18 * (luminance_was / 0.18).powf(contrast);

  Vec3::splat(luminance_is)
    .lerp(light * (luminance_is / luminance_was), saturation)
    .max(Vec3::ZERO)
}

fn encoded(colour: Vec3) -> Vec3 {
  colour.to_array().map(srgb_encoded).into()
}

type Reference = fn(Vec3) -> Vec3;

fn show(cases: &[(Vec3, Vec4)]) -> Option<Vec<Vec3>> {
  run_probe("shown_for_display(probe.first.rgb, probe.second)", cases)
}

fn run_probe(answer: &str, cases: &[(Vec3, Vec4)]) -> Option<Vec<Vec3>> {
  let cases: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|(colour, display)| (colour.extend(1.0), *display))
    .collect();
  let answered: Vec<Vec4> = run_wgsl_probe("common/display_transform", &format!("vec4<f32>({answer}, 1.0)"), &cases)?;

  Some(answered.into_iter().map(Vec4::truncate).collect())
}

fn display(mode: DisplayMode, contrast: f32, saturation: f32) -> Vec4 {
  Vec4::new(mode.get_index() as f32, contrast, saturation, 0.0)
}

fn colours() -> Vec<Vec3> {
  vec![
    Vec3::ZERO,
    Vec3::splat(0.01),
    Vec3::splat(0.18),
    Vec3::splat(0.5),
    Vec3::splat(1.0),
    Vec3::splat(4.0),
    Vec3::splat(16.0),
    Vec3::new(0.5, 0.2, 0.05),
    Vec3::new(4.0, 1.0, 0.1),
    Vec3::new(0.05, 0.3, 0.8),
    Vec3::new(0.41, 0.21, 0.03),
  ]
}

fn assert_close(actual: Vec3, expected: Vec3, what: &str) {
  assert!(
    (actual - expected).abs().max_element() < 2e-3,
    "{what}: shown {actual}, defined {expected}"
  );
}

#[test]
fn the_anchors_show_the_key_as_the_extended_reinhard_curve_does() {
  let daylit: f32 = ExposureHistogramUniform::get_daylit_key(ExposureHistogramUniform::get_daylight_scale(0.0));
  let shown = |colour: Vec3| srgb_encoded(luminance(colour));

  for contrast in [0.7, 1.0, 1.5] {
    for key in [0.0005, 0.005, daylit, 0.3] {
      let hue: Vec3 = DisplayMode::ANCHOR_HUE;
      let land: Vec3 = graded(hue * (key / luminance(hue)), contrast, 1.0);
      let reinhard: f32 = shown(extended_reinhard(land));

      for (mode, defined) in [
        (DisplayMode::Agx, agx as Reference),
        (DisplayMode::PbrNeutral, pbr_neutral),
      ] {
        // Below the least the transform shows, the key is held there, not matched.
        if luminance(land) < get_least_shown(defined, hue) {
          continue;
        }

        let anchored: f32 = shown(defined(land * mode.get_anchor_stops(key, contrast).exp2()));

        assert!(
          (anchored - reinhard).abs() < 0.002,
          "{mode:?} at {key} by {contrast}: {anchored} against {reinhard}"
        );
      }
    }
  }
}

/// A night's key below AgX's black is held there, so whatever is brighter stays out of the shoulder. PBR Neutral shows
/// the darkest land and keeps matching.
#[test]
fn a_key_under_the_transforms_black_is_held_at_it() {
  let least: f32 = get_least_shown(agx, DisplayMode::ANCHOR_HUE);

  assert!(least > 1e-4 && least < 1e-3, "AgX shows the land from {least}");
  assert_eq!(
    DisplayMode::Agx.get_anchor_stops(least / 30.0, 1.0),
    DisplayMode::Agx.get_anchor_stops(least / 2.0, 1.0)
  );
  assert!(DisplayMode::Agx.get_anchor_stops(least / 2.0, 1.0) < 3.0);
  assert!(get_least_shown(pbr_neutral, DisplayMode::ANCHOR_HUE) < 3e-5);
}

#[test]
fn the_anchors_stay_bounded_and_continuous_over_every_key() {
  for mode in [DisplayMode::Agx, DisplayMode::PbrNeutral] {
    for contrast in [0.5, 1.0, 2.0] {
      let stops: Vec<f32> = (0..=108)
        .map(|step| mode.get_anchor_stops((-23.25 + 0.25 * step as f32).exp2(), contrast))
        .collect();

      for pair in stops.windows(2) {
        assert!((pair[1] - pair[0]).abs() < 0.5, "{mode:?} by {contrast}: {pair:?}");
      }

      for stop in stops {
        assert!((-5.5..7.5).contains(&stop), "{mode:?} by {contrast}: {stop}");
      }
    }
  }
}

#[test]
fn the_transforms_show_light_as_their_definitions_do() {
  let modes: [(DisplayMode, Reference); 3] = [
    (DisplayMode::PbrNeutral, pbr_neutral),
    (DisplayMode::Agx, agx),
    (DisplayMode::ExtendedReinhard, extended_reinhard),
  ];
  let cases: Vec<(Vec3, Vec4)> = modes
    .iter()
    .flat_map(|(mode, _)| colours().into_iter().map(|colour| (colour, display(*mode, 1.0, 1.0))))
    .collect();
  let Some(shown) = show(&cases) else {
    return;
  };

  for (index, (colour, _)) in cases.iter().enumerate() {
    let (mode, defined) = modes[index / colours().len()];
    let expected: Vec3 = encoded(defined(*colour).clamp(Vec3::ZERO, Vec3::splat(f32::MAX)));

    // The extended Reinhard curve is not clamped: a value past one stays past one, as the present writes it.
    assert_close(shown[index], expected, &format!("{mode:?} {colour}"));
  }
}

#[test]
fn pbr_neutral_keeps_colour_and_agx_bleaches_bright_light() {
  let orange: Vec3 = Vec3::new(0.5, 0.2, 0.1);
  let land: Vec3 = Vec3::new(0.012, 0.01, 0.005);
  let cases: Vec<(Vec3, Vec4)> = vec![
    (orange, display(DisplayMode::PbrNeutral, 1.0, 1.0)),
    (orange, display(DisplayMode::Agx, 1.0, 1.0)),
    (orange * 16.0, display(DisplayMode::Agx, 1.0, 1.0)),
    (land, display(DisplayMode::PbrNeutral, 1.0, 1.0)),
  ];
  let Some(shown) = show(&cases) else {
    return;
  };
  let chroma = |encoded: Vec3| (encoded.max_element() - encoded.min_element()) / encoded.max_element();
  assert_close(shown[0], encoded(orange), "PBR Neutral under its shoulder");
  assert!(
    chroma(shown[2]) < chroma(shown[1]) * 0.6,
    "AgX bleaches: {} at sixteen times, {} at one",
    chroma(shown[2]),
    chroma(shown[1])
  );
  assert!(
    chroma(shown[3]) < chroma(encoded(extended_reinhard(land))) * 1.15,
    "PBR Neutral keeps the dark land's chroma: {} against the extended Reinhard curve's {}",
    chroma(shown[3]),
    chroma(encoded(extended_reinhard(land)))
  );
}

#[test]
fn the_grading_pivots_on_middle_grey_and_keeps_luminance() {
  let colour: Vec3 = Vec3::new(0.41, 0.21, 0.03);
  let grey: Vec3 = Vec3::splat(0.18);
  let cases: Vec<(Vec3, Vec4)> = vec![
    (colour, display(DisplayMode::PbrNeutral, 1.0, 1.0)),
    (grey, display(DisplayMode::PbrNeutral, 1.6, 1.0)),
    (colour, display(DisplayMode::PbrNeutral, 1.3, 0.5)),
    (colour, display(DisplayMode::PbrNeutral, 1.0, 0.0)),
    (colour, display(DisplayMode::PbrNeutral, 1.0, 1.0) + Vec4::W),
    (colour, display(DisplayMode::PbrNeutral, 1.3, 0.5) + Vec4::W),
  ];
  let Some(shown) = show(&cases) else {
    return;
  };

  assert_close(shown[0], encoded(pbr_neutral(colour)), "ungraded");
  assert_close(shown[1], encoded(pbr_neutral(grey)), "middle grey under contrast");
  assert_close(shown[2], encoded(pbr_neutral(graded(colour, 1.3, 0.5))), "graded");
  assert!(
    (shown[3].x - shown[3].z).abs() < 1e-3,
    "saturation nought is grey: {}",
    shown[3]
  );
  assert_close(shown[4], encoded(pbr_neutral(colour * 2.0)), "a stop up");
  assert_close(
    shown[5],
    encoded(pbr_neutral(graded(colour, 1.3, 0.5) * 2.0)),
    "a stop up after the grading",
  );
}

/// With a night's key held at AgX's black, the lift would show the moonlit bright end stops over the extended Reinhard
/// curve, so the bright end is matched instead. With no bright end metered, or a key the transform shows, the lift is
/// the key's anchor.
#[test]
fn the_lift_never_shows_the_bright_end_brighter_than_the_extended_reinhard_curve() {
  let (night, moonlit): (f32, f32) = (2e-5, 2e-3);
  let held: f32 = DisplayMode::Agx.get_anchor_stops(night, 1.0);
  let lift: f32 = DisplayMode::Agx.get_lift(night, Some(moonlit), 1.0);
  let hue: Vec3 = DisplayMode::ANCHOR_HUE;
  let bright: Vec3 = hue * (moonlit / luminance(hue));
  let shown = |colour: Vec3| srgb_encoded(luminance(colour));

  assert!(lift < held, "{lift} against the held {held}");
  assert!((shown(agx(bright * lift.exp2())) - shown(extended_reinhard(bright))).abs() < 0.002);
  assert_eq!(DisplayMode::Agx.get_lift(night, None, 1.0), held);
  assert_eq!(DisplayMode::ExtendedReinhard.get_lift(night, Some(moonlit), 1.0), 0.0);

  // Within the transform's range the key decides, whatever its bright end.
  let dusk: f32 = 5e-3;

  assert_eq!(
    DisplayMode::Agx.get_lift(dusk, Some(dusk * 256.0), 1.0),
    DisplayMode::Agx.get_anchor_stops(dusk, 1.0)
  );
}

fn shown_colours() -> Vec<Vec3> {
  vec![
    Vec3::splat(0.03),
    Vec3::splat(0.25),
    Vec3::splat(0.6),
    Vec3::splat(0.92),
    Vec3::new(0.6, 0.5, 0.4),
    Vec3::new(0.25, 0.32, 0.55),
    Vec3::new(0.9, 0.84, 0.78),
    Vec3::new(0.05, 0.06, 0.09),
  ]
}

#[test]
fn the_display_inverse_shows_what_it_was_given() {
  let mut cases: Vec<(Vec3, Vec4)> = Vec::new();

  for mode in [DisplayMode::ExtendedReinhard, DisplayMode::Agx, DisplayMode::PbrNeutral] {
    for (contrast, saturation, lift) in [(1.0, 1.0, 0.0), (0.8, 1.2, 2.0), (1.3, 0.8, -1.0)] {
      for colour in shown_colours() {
        cases.push((colour, Vec4::new(mode.get_index() as f32, contrast, saturation, lift)));
      }
    }
  }

  let Some(shown) = run_probe(
    "shown_for_display(scene_for_display(probe.first.rgb, probe.second), probe.second)",
    &cases,
  ) else {
    return;
  };

  for ((colour, display), shown) in cases.iter().zip(shown) {
    assert!(
      (shown - *colour).abs().max_element() < 2e-3,
      "{display}: {shown} against {colour}"
    );
  }
}

#[test]
fn the_display_inverse_shows_a_grey_under_any_grading() {
  let mut cases: Vec<(Vec3, Vec4)> = Vec::new();

  for mode in [DisplayMode::ExtendedReinhard, DisplayMode::Agx, DisplayMode::PbrNeutral] {
    for (contrast, saturation) in [(0.5, 0.0), (2.0, 0.0), (0.5, 2.0), (2.0, 2.0)] {
      for grey in [0.2, 0.5, 0.85] {
        cases.push((
          Vec3::splat(grey),
          Vec4::new(mode.get_index() as f32, contrast, saturation, 0.0),
        ));
      }
    }
  }

  let Some(shown) = run_probe(
    "shown_for_display(scene_for_display(probe.first.rgb, probe.second), probe.second)",
    &cases,
  ) else {
    return;
  };

  for ((grey, display), shown) in cases.iter().zip(shown) {
    assert!(
      (shown - *grey).abs().max_element() < 2e-3,
      "{display}: {shown} against {grey}"
    );
  }
}

/// The inverse is exact within 2e-5 across the sigmoid's range.
#[test]
fn agxs_sigmoid_inverse_finds_what_it_curved() {
  let cases: Vec<(Vec3, Vec4)> = (0..=40)
    .map(|step| {
      let x: f32 = step as f32 / 40.0;

      (Vec3::new(x, (x * 0.9 + 0.03).min(1.0), (1.0 - x).max(0.0)), Vec4::ZERO)
    })
    .collect();
  let Some(found) = run_probe("agx_contrast_inverse(agx_contrast(probe.first.rgb))", &cases) else {
    return;
  };

  for ((encoded, _), found) in cases.iter().zip(found) {
    assert!(
      (found - *encoded).abs().max_element() < 2e-5,
      "{encoded}: found {found}"
    );
  }
}

/// White and above come back as bounded light, shown within half an eight-bit step of white, since the asymptote would
/// ask for near endless light.
#[test]
fn pbr_neutrals_inverse_is_bounded_at_white() {
  let neutral: Vec4 = display(DisplayMode::PbrNeutral, 1.0, 1.0);
  let cases: Vec<(Vec3, Vec4)> = [
    Vec3::ONE,
    Vec3::splat(1.5),
    Vec3::new(1.2, 0.95, 0.8),
    Vec3::new(1.0, 0.6, 0.3),
  ]
  .into_iter()
  .map(|shown| (shown, neutral))
  .collect();
  let (Some(light), Some(shown)) = (
    run_probe("scene_for_display(srgb_encoded(probe.first.rgb), probe.second)", &cases),
    run_probe(
      "srgb_decoded(shown_for_display(scene_for_display(srgb_encoded(probe.first.rgb), probe.second), \
       probe.second))",
      &cases,
    ),
  ) else {
    return;
  };

  for ((colour, _), (light, shown)) in cases.iter().zip(light.iter().zip(shown)) {
    assert!(light.is_finite() && light.max_element() < 31.0, "{colour}: {light}");
    assert!(shown.max_element() > 1.0 - 1.0 / 255.0, "{colour}: shows {shown}");
  }
}

/// A display-referred picture enters the scene so that any display shows it as the extended Reinhard curve shows its
/// light; under the extended Reinhard curve it enters unchanged.
#[test]
fn a_picture_shows_under_every_display_as_the_extended_reinhard_curve_shows_it() {
  let mut cases: Vec<(Vec3, Vec4)> = Vec::new();

  for mode in [DisplayMode::ExtendedReinhard, DisplayMode::Agx, DisplayMode::PbrNeutral] {
    for (contrast, saturation, lift) in [(1.0, 1.0, 0.0), (1.2, 1.1, 2.5)] {
      for colour in shown_colours() {
        cases.push((colour, Vec4::new(mode.get_index() as f32, contrast, saturation, lift)));
      }
    }
  }

  let shown_entered: &str = "shown_for_display(untonemapped(srgb_decoded(picture_for_display(probe.first.rgb, \
                             probe.second)), 1.0), probe.second)";
  let shown_light: &str = "shown_for_display(picture_light_for_display(untonemapped(srgb_decoded(probe.first.rgb), \
                           1.0), probe.second), probe.second)";
  let curve_showing: &str = "tonemap(srgb_encoded(untonemapped(srgb_decoded(probe.first.rgb), 1.0)), 1.0)";
  let unchanged: &str = "picture_for_display(probe.first.rgb, probe.second)";
  let (Some(shown), Some(lit), Some(reinhard), Some(entered)) = (
    run_probe(shown_entered, &cases),
    run_probe(shown_light, &cases),
    run_probe(curve_showing, &cases),
    run_probe(unchanged, &cases),
  ) else {
    return;
  };

  for (index, (colour, display)) in cases.iter().enumerate() {
    if display.x as u32 == DisplayMode::ExtendedReinhard.get_index() {
      assert!(
        (entered[index] - *colour).abs().max_element() < 1e-6,
        "{display}: entered changed"
      );
    } else {
      assert!(
        (shown[index] - reinhard[index]).abs().max_element() < 2e-3,
        "{display}: {} against the extended Reinhard curve's {}",
        shown[index],
        reinhard[index]
      );
      assert!(
        (lit[index] - reinhard[index]).abs().max_element() < 2e-3,
        "{display}: light {} against the extended Reinhard curve's {}",
        lit[index],
        reinhard[index]
      );
    }
  }
}

#[test]
fn a_picture_comes_back_out_of_the_display_it_entered_by() {
  let mut cases: Vec<(Vec3, Vec4)> = Vec::new();

  for mode in [DisplayMode::ExtendedReinhard, DisplayMode::Agx, DisplayMode::PbrNeutral] {
    for (contrast, saturation, lift) in [(1.0, 1.0, 0.0), (1.2, 1.1, 2.5), (0.8, 0.9, -1.5)] {
      for colour in shown_colours() {
        cases.push((colour, Vec4::new(mode.get_index() as f32, contrast, saturation, lift)));
      }
    }
  }

  let Some(back) = run_probe(
    "picture_from_display(picture_for_display(probe.first.rgb, probe.second), probe.second)",
    &cases,
  ) else {
    return;
  };

  for ((colour, display), back) in cases.iter().zip(back) {
    assert!(
      (back - *colour).abs().max_element() < 2e-3,
      "{display}: {back} against {colour}"
    );
  }
}
