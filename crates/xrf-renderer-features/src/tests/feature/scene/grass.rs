use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::RenderFoliageSway;
use xrf_renderer_scene::GrassLevel;
use xrf_renderer_scene::fixtures::test_context::create_test_context;
use xrf_renderer_scene::fixtures::test_time::frame_at;

use crate::feature::scene::grass::build::grass_build_size::GrassBuildSize;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::grass::wind::grass_wind::GrassWind;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;

/// Least storage binding size of any supported adapter: 128 MiB.
const BINDING_LIMIT: u64 = 128 << 20;

const SWAYS: [RenderFoliageSway; 2] = [
  RenderFoliageSway {
    amplitude: 0.2,
    turn_period: 20.0,
    wave_vector: Vec3::new(0.03, 0.02, -0.05),
    wave_frequency: 0.2,
  },
  RenderFoliageSway {
    amplitude: 0.1,
    turn_period: 1.0,
    wave_vector: Vec3::new(0.05, 0.02, -0.03),
    wave_frequency: 0.4,
  },
];

// `bwdithermap(2, dither)`: `magic4x4` over sixteen by sixteen, the coarse cell's value scaled by 254 / 16 and the fine
// one's by a sixteenth of that.
#[test]
fn lays_out_the_engines_dither_column_by_row() {
  let dither: [u32; 256] = GrassLevel::create_dither();

  assert_eq!(dither[0], 0);
  // `magic4x4[0][1]`, 14, over a coarse cell of 15.875.
  assert_eq!(dither[1], 222);
  // `magic4x4[1][0]`, 11, coarse steps and nothing finer.
  assert_eq!(dither[16], 175);
  // Nothing coarse, and a sixteenth of `magic4x4[1][0]`'s eleven steps.
  assert_eq!(dither[4 * 16], 11);
  // Both cells at `magic4x4[2][2]`, 15.
  assert_eq!(dither[10 * 16 + 10], 253);
  assert_eq!(dither.iter().max(), Some(&253));
}

#[test]
fn holds_a_cell_a_slot_the_planting_reaches_and_rebuilds_for_a_want_past_it_or_under_half() {
  // The engine's radius of 49 reaches 24 slots each way; its density of 0.6 gives five by five candidates.
  let held: GrassBuildSize = GrassBuildSize::wanted(24, 25, BINDING_LIMIT);

  assert_eq!(held.cells, 49 * 49);
  assert_eq!(held.per_cell, 25);
  assert_eq!(held.bands, 25);
  assert_eq!(held.capacity, (49 * 49 * 25_u32).next_power_of_two());
  assert!(held.is_fitting(&held));
  assert!(!held.is_fitting(&GrassBuildSize::wanted(26, 25, BINDING_LIMIT)));
  assert!(!held.is_fitting(&GrassBuildSize::wanted(24, 36, BINDING_LIMIT)));
  assert!(held.is_fitting(&GrassBuildSize::wanted(22, 25, BINDING_LIMIT)));
  assert!(!held.is_fitting(&GrassBuildSize::wanted(8, 25, BINDING_LIMIT)));
}

// A radius and a spacing beyond the settings still fit one binding, with no overflow.
#[test]
fn bounds_a_want_past_any_setting_by_the_binding() {
  let wanted: GrassBuildSize = GrassBuildSize::wanted(u32::MAX, u32::MAX, BINDING_LIMIT);

  assert_eq!(u64::from(wanted.capacity), BINDING_LIMIT / GrassBuildSize::ITEM_BYTES);
  assert_eq!(wanted.per_cell, 1);
  assert_eq!(wanted.bands, u32::MAX);
}

#[test]
fn sways_the_grass_on_its_two_winds_and_stills_it_without_wind() {
  let mut wind: GrassWind = GrassWind::default();

  wind.advance(frame_at(0.0, None), Some(SWAYS));

  let blowing = wind.advance(frame_at(0.5, Some(0.0)), Some(SWAYS));

  assert!((blowing.wind_1.length() - 0.2).abs() < 1e-5);
  // Half a turn of the second wind, which starts along `-z`.
  assert!(blowing.wind_2.distance(Vec4::new(0.0, 0.0, 0.1, 0.0)) < 1e-5);
  assert!(blowing.wave_1.distance(Vec4::new(0.03, 0.02, -0.05, 0.1)) < 1e-5);
  assert!((blowing.wave_2.w - 0.2).abs() < 1e-5);
  assert_eq!(wind.advance(frame_at(1.0, Some(0.5)), None).wind_1.length(), 0.0);
}

// The clock runs back for a sequence at an earlier time; past a second the step is fixed.
#[test]
fn turns_by_the_fallback_step_where_the_clock_ran_back_or_leapt() {
  let turned = |previous: f64, now: f64| {
    let mut wind: GrassWind = GrassWind::default();

    wind.advance(frame_at(previous, None), Some(SWAYS));
    wind.advance(frame_at(now, Some(previous)), Some(SWAYS))
  };
  let fallback = turned(0.0, 0.03);

  assert_eq!(turned(10.0, 5.0).wave_1, fallback.wave_1);
  assert_eq!(turned(0.0, 30.0).wave_1, fallback.wave_1);
}

#[test]
fn carries_the_last_frames_sway_for_the_tufts_motion() {
  let mut wind: GrassWind = GrassWind::default();
  let first = wind.advance(frame_at(0.0, None), Some(SWAYS));

  // A first frame has no motion.
  assert_eq!(first.previous_wind_1, first.wind_1);
  assert_eq!(first.previous_wave_2, first.wave_2);

  let second = wind.advance(frame_at(0.5, Some(0.0)), Some(SWAYS));

  assert_eq!(second.previous_wind_1, first.wind_1);
  assert_eq!(second.previous_wind_2, first.wind_2);
  assert_eq!(second.previous_wave_1, first.wave_1);
  assert_ne!(second.wind_1, first.wind_1);
}

// The ring left stale by a jump is planted within a budget a frame, nearest first. After a cut it is planted whole at
// once, and again if that frame was abandoned; a motion restart alone keeps the budget.
#[test]
fn plants_the_whole_ring_at_once_after_a_cut() {
  let Some(context) = create_test_context("to hold the grass's readbacks") else {
    return;
  };
  let mut grass: GrassView = GrassView::new(&context.device);

  assert_eq!(grass.get_budget(false), 2048);
  assert_eq!(grass.get_budget(true), 32768);

  grass.restart(ViewRestart::Motion);

  assert_eq!(grass.get_budget(false), 2048);

  grass.restart(ViewRestart::Cut);

  assert_eq!(grass.get_budget(false), u32::MAX);
  assert_eq!(grass.get_budget(true), u32::MAX);

  // The cut's frame plants the whole ring but is abandoned, so the next plants it whole again.
  assert_eq!(grass.take_budget(false), u32::MAX);
  grass.abandon_frame();
  assert_eq!(grass.take_budget(false), u32::MAX);

  // Once submitted, the cut is spent: a later abandoned frame plants within the budget again.
  assert_eq!(grass.take_budget(false), 2048);
  grass.abandon_frame();
  assert_eq!(grass.get_budget(false), 2048);
}
