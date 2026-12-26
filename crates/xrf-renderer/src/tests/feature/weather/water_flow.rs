use xrf_renderer_contract::{RENDER_STRONGEST_WIND, RenderRefractiveWaterSettings, RenderWind};

use crate::feature::weather::water::refractive::refractive_water_scroll::RefractiveWaterScroll;
use crate::feature::weather::water::refractive::water_flow::WaterFlow;
use crate::feature::weather::water::refractive::water_weather::WaterWeather;
use crate::tests::support::test_time::frame_at;

fn wind(strength: f32) -> WaterWeather {
  WaterWeather {
    wind: RenderWind {
      direction: 0.0,
      speed: strength * RENDER_STRONGEST_WIND,
    },
    rain: 0.5,
  }
}

#[test]
fn a_change_of_wind_changes_how_fast_the_water_moves_not_where_it_stands() {
  let settings: RenderRefractiveWaterSettings = RenderRefractiveWaterSettings {
    calm_flow: 0.2,
    ..RenderRefractiveWaterSettings::default()
  };
  let mut flow: WaterFlow = WaterFlow::default();

  flow.advance(frame_at(1000.0, None), &settings, wind(0.0));
  flow.advance(frame_at(1100.0, Some(1000.0)), &settings, wind(0.0));

  let calm: WaterFlow = flow;

  // A strong wind a frame later moves the maps by that frame's seconds alone, at its own pace.
  flow.advance(frame_at(1100.1, Some(1100.0)), &settings, wind(1.0));

  assert!((flow.waves - calm.waves - 0.1 * 0.97).abs() < 1e-6);
  assert!(((flow.gusts[0] - calm.gusts[0]).hypot(flow.gusts[1] - calm.gusts[1]) - 0.1).abs() < 1e-6);
  // Before it, the calm drifted at its floor times the calm flow for the hundred seconds drawn.
  assert!((calm.waves - 100.0 * 0.45 * f64::from(settings.calm_flow)).abs() < 1e-6);
  assert_eq!(calm.gusts, [0.0; 2]);
}

#[test]
fn the_flow_scales_every_scroll_and_none_stills_them() {
  let still: RenderRefractiveWaterSettings = RenderRefractiveWaterSettings {
    flow: 0.0,
    ..RenderRefractiveWaterSettings::default()
  };
  let mut flow: WaterFlow = WaterFlow::default();

  flow.advance(frame_at(0.0, None), &still, wind(0.5));
  flow.advance(frame_at(60.0, Some(0.0)), &still, wind(0.5));

  assert_eq!(
    [flow.seconds, flow.waves, flow.heights, flow.gusts[0], flow.gusts[1]],
    [0.0; 5]
  );
  assert!(flow.ripples > 0.0);
}

#[test]
fn a_change_of_rain_changes_how_fast_the_ripples_run_not_where_they_stand() {
  let settings: RenderRefractiveWaterSettings = RenderRefractiveWaterSettings::default();
  let mut flow: WaterFlow = WaterFlow::default();
  let rain = |rain: f32| WaterWeather { rain, ..wind(0.0) };

  flow.advance(frame_at(36_000.0, None), &settings, rain(0.4));
  flow.advance(frame_at(36_100.0, Some(36_000.0)), &settings, rain(0.4));

  let light: WaterFlow = flow;

  flow.advance(frame_at(36_100.1, Some(36_100.0)), &settings, rain(0.625));

  // 100 s at the light rain's pace (density times 1.6), then 0.1 s at the heavy rain's.
  assert!((light.ripples - 100.0 * 0.64_f64.max(0.65)).abs() < 1e-6);
  assert!((flow.ripples - light.ripples - 0.1 * 1.0).abs() < 1e-6);
}

#[test]
fn a_frame_moves_the_maps_alike_after_a_day() {
  let settings: RenderRefractiveWaterSettings = RenderRefractiveWaterSettings::default();
  let step = |start: f64| {
    let mut flow: WaterFlow = WaterFlow::default();

    flow.advance(frame_at(start, None), &settings, wind(400.0));
    flow.advance(frame_at(start + 60.0, Some(start)), &settings, wind(400.0));

    let before: RefractiveWaterScroll = RefractiveWaterScroll::new(&flow, false);

    flow.advance(
      frame_at(start + 60.0 + 1.0 / 160.0, Some(start + 60.0)),
      &settings,
      wind(400.0),
    );

    let after: RefractiveWaterScroll = RefractiveWaterScroll::new(&flow, false);
    let moved = |from: f32, to: f32| {
      let change: f32 = (to - from).rem_euclid(1.0);

      change.min(1.0 - change)
    };

    [
      moved(before.heights.x, after.heights.x),
      moved(before.wave_layers[1].z, after.wave_layers[1].z),
      moved(before.map_offsets[1].z, after.map_offsets[1].z),
      moved(before.ripple_clocks.y, after.ripple_clocks.y),
    ]
  };
  let (minute, day): ([f32; 4], [f32; 4]) = (step(0.0), step(86_400.0));

  for (first, later) in minute.into_iter().zip(day) {
    assert!(first > 0.0, "{minute:?}");
    assert!((first - later).abs() < first * 1e-3, "{minute:?} against {day:?}");
  }
}

#[test]
fn waves_run_over_the_surface_by_the_root_of_their_length() {
  // Short enough that no layer wraps.
  let flow: WaterFlow = WaterFlow {
    waves: 0.5,
    ..WaterFlow::default()
  };
  let [first, second] = RefractiveWaterScroll::new(&flow, true).wave_layers;
  let runs: [f32; 4] = [first.x, first.z, second.x, second.z];

  // A layer's repeat spans `1 / tile` of the surface.
  let lengths: [f32; 4] = RefractiveWaterScroll::WAVE_TILES.map(|tile| 1.0 / tile);
  let get_speed = |layer: usize| runs[layer] * lengths[layer];

  for layer in 1..4 {
    let expected: f32 = (lengths[layer] / lengths[0]).sqrt();

    assert!(
      (get_speed(layer) / get_speed(0) - expected).abs() < 1e-5,
      "layer {layer}"
    );
  }
}

#[test]
fn each_read_stands_where_the_sums_put_it() {
  let mut flow: WaterFlow = WaterFlow::default();

  (flow.seconds, flow.waves, flow.heights, flow.gusts, flow.ripples) = (12.5, 7.25, 3.5, [0.75, -1.5], 8.0);

  let scroll: RefractiveWaterScroll = RefractiveWaterScroll::new(&flow, false);
  let marched: RefractiveWaterScroll = RefractiveWaterScroll::new(&flow, true);
  let wrap = |value: f64| value.rem_euclid(1.0) as f32;
  let (across, down): (f64, f64) = (7.25 * 0.065, 7.25 * 0.445);
  let (cos, sin, tile): (f64, f64, f64) = (0.484810, 0.874620, f64::from(RefractiveWaterScroll::WAVE_TILES[1]));

  assert!((scroll.heights.x - wrap(3.5 * 0.065)).abs() < 1e-6);
  assert!((scroll.heights.w - wrap(3.5 * 0.241)).abs() < 1e-6);
  assert!((scroll.wave_layers[0].z - wrap((cos * across - sin * down) * tile + 7.25 * 0.3 * tile.sqrt())).abs() < 1e-5);
  assert!((scroll.wave_layers[0].w - wrap((sin * across + cos * down) * tile)).abs() < 1e-5);
  assert!((marched.wave_layers[0].z - wrap(7.25 * 0.3 * tile.sqrt())).abs() < 1e-5);
  assert_eq!(marched.wave_layers[0].w, 0.0);
  assert!((scroll.map_offsets[1].z - wrap((across + 0.75) * 0.1)).abs() < 1e-6);
  assert!((marched.map_offsets[1].w - wrap(-1.5 * 0.1)).abs() < 1e-6);
  assert!((scroll.flow_scrolls.y - wrap(12.5 * 0.07)).abs() < 1e-6);
  assert!((scroll.ripple_clocks.x - wrap(8.0 * 1.05)).abs() < 1e-6);
  assert!((scroll.ripple_clocks.z - wrap(8.0 * 1.58)).abs() < 1e-6);
}
