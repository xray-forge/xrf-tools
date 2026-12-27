use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraFrustum, CameraView, RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::cascade_split_state::CascadeSplitState;
use crate::feature::lighting::shadows::cascades::cascade_stray::CascadeStray;
use crate::feature::lighting::shadows::cascades::received_views::ReceivedViews;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::shadow_prefetch::ShadowPrefetch;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::{BANDS, LevelShadows, SWEEP_MOST, SWEEP_SLICES};
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_caster_opacity::ShadowCasterOpacity;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::statics_feature::StaticsFeature;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::lighting::sun::sun_aim::SunAim;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::lighting::sun::sun_level_extent::SunLevelExtent;
use crate::lighting::sun::sun_view_rays::SunViewRays;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;
use crate::scene::static_scene::static_change_log::StaticChangeLog;
use crate::scene::static_scene::static_depth_range::StaticDepthRange;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_time::at;

fn camera(position: Vec3, (heading, pitch): (f32, f32), fov: f32) -> CameraView {
  let (heading, pitch): (f32, f32) = (heading.to_radians(), pitch.to_radians());
  let look: Vec3 = Vec3::new(heading.sin() * pitch.cos(), -pitch.sin(), -heading.cos() * pitch.cos());

  CameraView::new(
    position,
    glam::camera::rh::view::look_at_mat4(position, position + look, Vec3::Y),
    fov,
    1.7,
    0.2,
    5000.0,
  )
}

#[test]
fn samples_the_reach_a_narrow_view_sees() {
  let view: CameraView = camera(Vec3::new(64.0, -2.4, -232.8), (157.4, 5.9), 8.0);
  let points: Vec<Vec3> = LevelShadows::sample_seen(&view, 111.0);

  let frustum: CameraFrustum = view.get_frustum();

  assert!(!points.is_empty());
  assert!(points.iter().all(|point| frustum.reaches(point.extend(0.01))));
  assert!(points.iter().any(|point| point.distance(view.position) < 20.0));
  assert!(points.iter().all(|point| point.distance(view.position) <= 111.0 + 1e-3));
}

#[test]
fn samples_the_reach_a_wide_view_sees_near_and_at_its_end() {
  let view: CameraView = camera(Vec3::ZERO, (0.0, 10.0), 67.5);
  let points: Vec<Vec3> = LevelShadows::sample_seen(&view, 50.0);
  let frustum: CameraFrustum = view.get_frustum();

  assert!(points.iter().all(|point| frustum.reaches(point.extend(0.01))));
  assert!(points.iter().any(|point| point.distance(view.position) < 5.0));
  assert!(
    points
      .iter()
      .any(|point| (point.distance(view.position) - 50.0).abs() < 1e-3)
  );
}

#[test]
fn widens_the_nearest_cascades_bands_alone() {
  assert_eq!(
    LevelShadows::get_cascade_blends(0.08).to_array(),
    [0.2, 0.2, 0.08, 0.08]
  );
  assert_eq!(LevelShadows::get_cascade_blends(0.3).to_array(), [0.3, 0.3, 0.3, 0.3]);
}

fn held() -> CascadeSplitState {
  CascadeSplitState {
    is_held: true,
    ..CascadeSplitState::default()
  }
}

fn swayed(due: u32) -> CascadeSplitState {
  CascadeSplitState {
    is_swayed: true,
    due,
    ..held()
  }
}

fn choose(state: CascadeSplitState) -> Option<(CascadeDraw, bool)> {
  state.choose()
}

#[test]
fn draws_nothing_while_the_static_layer_holds_and_nothing_sways_or_moves() {
  assert_eq!(choose(held()), None);
}

#[test]
fn draws_a_new_static_layer_where_the_held_one_went_stale() {
  let stale: CascadeSplitState = CascadeSplitState {
    is_held: false,
    is_stale: true,
    ..held()
  };

  assert_eq!(choose(stale), Some((CascadeDraw::Static, false)));
  // One swapped for the layer drawn ahead still holds, with the trees drawn over it.
  assert_eq!(
    choose(CascadeSplitState {
      is_stale: true,
      ..held()
    }),
    Some((CascadeDraw::Swaying, false))
  );
}

// A change under a static layer shows in the main view at once, so its shadow must too.
#[test]
fn draws_a_static_layer_what_stands_still_changed_under_at_once() {
  assert_eq!(
    choose(CascadeSplitState {
      is_held: false,
      is_changed: true,
      is_stale: true,
      ..held()
    }),
    Some((CascadeDraw::Static, true))
  );
}

#[test]
fn sweeps_the_slices_the_sway_s_interval_reached_at_once() {
  assert_eq!(choose(swayed(1)), Some((CascadeDraw::Banded(0, 1), true)));
  assert_eq!(
    choose(CascadeSplitState {
      sweep: Some(2),
      due: 5,
      ..held()
    }),
    Some((CascadeDraw::Banded(2, 5), true)),
    "a sweep under way finishes though the sway no longer shows"
  );
  assert_eq!(
    choose(CascadeSplitState {
      sweep: Some(5),
      due: 5,
      ..held()
    }),
    None,
    "no slice fell due since its last"
  );
}

#[test]
fn paces_a_sweep_s_slices_by_the_time_since_it_started() {
  let sway = |seconds: f64| ShadowSway {
    amplitude: 1.0,
    reach: 20.0,
    time: at(seconds),
    places: &[],
  };
  let interval: f32 = 1.0 / 30.0;

  assert_eq!(sway(1.0).get_swept(at(1.0), interval, 16), 1, "the first at its start");
  assert_eq!(sway(1.0 + 1.0 / 150.0).get_swept(at(1.0), interval, 16), 4);
  assert_eq!(
    sway(1.1).get_swept(at(1.0), interval, 16),
    16,
    "all once its interval passed"
  );
  assert_eq!(
    sway(0.5).get_swept(at(1.0), interval, 16),
    16,
    "one started ahead of the clock finishes"
  );
}

// Each frame draws the nearest cascade's run and at most one other's, so every cascade gets a turn within four frames
// and catches up the frames since.
#[test]
fn sweeps_the_farther_cascades_on_frames_of_their_own() {
  for frame in 0..16_u64 {
    let drawn: Vec<usize> = (0..RENDER_MAX_SHADOW_CASCADES)
      .filter(|index| LevelShadows::get_sweep_due(*index, frame, true, (0, SWEEP_SLICES)) > 0)
      .collect();

    assert_eq!(drawn.len(), 2, "frame {frame}: {drawn:?}");
    assert_eq!(drawn[0], 0, "frame {frame}: the nearest every frame");
  }

  for index in 0..RENDER_MAX_SHADOW_CASCADES {
    let turns: Vec<u64> = (0..16_u64)
      .filter(|frame| LevelShadows::get_sweep_due(index, *frame, true, (2, 3)) > 2)
      .collect();

    assert!(
      turns.windows(2).all(|pair| pair[1] - pair[0] <= 4),
      "cascade {index}: {turns:?}"
    );
  }

  assert_eq!(LevelShadows::get_sweep_due(0, 5, true, (2, 16)), 2 + SWEEP_MOST);
  assert_eq!(
    LevelShadows::get_sweep_due(2, 4, true, (2, 16)),
    16,
    "four frames' worth on its turn"
  );
  assert_eq!(LevelShadows::get_sweep_due(2, 5, true, (2, 16)), 2, "none off its turn");
  assert_eq!(
    LevelShadows::get_sweep_due(2, 5, false, (2, 16)),
    2 + SWEEP_MOST,
    "every frame while staggering is off"
  );
}

// A sweep that waited frames for its turn starts where its cadence put it, so its rate holds.
#[test]
fn starts_a_sweep_on_its_cadence_while_that_is_within_an_interval() {
  let sway = |seconds: f64| ShadowSway {
    amplitude: 1.0,
    reach: 20.0,
    time: at(seconds),
    places: &[],
  };
  let interval: f32 = 0.25;

  assert_eq!(sway(1.3).get_sweep_start(at(1.0), interval), at(1.25), "on its cadence");
  assert_eq!(sway(1.25).get_sweep_start(at(1.0), interval), at(1.25));
  assert_eq!(sway(1.2).get_sweep_start(at(1.0), interval), at(1.2), "early: now");
  assert_eq!(sway(2.0).get_sweep_start(at(1.0), interval), at(2.0), "long after: now");
}

#[test]
fn caps_each_cascade_s_sway_rate_the_last_for_those_past_the_list() {
  let settings: RenderShadowSettings = RenderShadowSettings {
    sway_rates: vec![60.0, 30.0, 120.0],
    ..RenderShadowSettings::default()
  };
  let none: RenderShadowSettings = RenderShadowSettings {
    sway_rates: Vec::new(),
    ..RenderShadowSettings::default()
  };

  assert_eq!(settings.get_sway_interval(0), 1.0 / 60.0);
  assert_eq!(settings.get_sway_interval(1), 1.0 / 30.0);
  assert_eq!(settings.get_sway_interval(2), 1.0 / 60.0, "at most 60 a second");
  assert_eq!(settings.get_sway_interval(3), 1.0 / 60.0, "the last rate");
  assert_eq!(none.get_sway_interval(0), 1.0 / 60.0);
}

#[test]
fn caps_the_turning_sun_s_rate() {
  let interval = |sun_rate: f32| -> f32 {
    RenderShadowSettings {
      sun_rate,
      ..RenderShadowSettings::default()
    }
    .get_sun_interval()
  };

  assert_eq!(interval(20.0), 1.0 / 20.0);
  assert_eq!(interval(0.0), 1.0);
  assert_eq!(interval(500.0), 1.0 / 120.0);
  assert_eq!(interval(f32::NAN), 1.0 / 120.0);
}

#[test]
fn draws_what_moves_every_frame_over_the_kept_layer_while_the_trees_wait() {
  let moving: CascadeSplitState = CascadeSplitState {
    has_moving: true,
    is_kept: true,
    ..held()
  };

  assert_eq!(choose(moving), Some((CascadeDraw::Cached, true)));
  // Not kept yet: its trees are drawn at once over its static layer, with what moves.
  assert_eq!(
    choose(CascadeSplitState {
      is_kept: false,
      ..moving
    }),
    Some((CascadeDraw::Swaying, true))
  );
}

// Kept cascades due only for the sway sweep their trees slice by slice into their kept layers, with moving casters
// composed on top in between.
#[test]
fn sweeps_a_kept_cascade_s_sway_under_its_dynamic_casters() {
  let kept = |due: u32| CascadeSplitState {
    has_moving: true,
    is_kept: true,
    ..swayed(due)
  };

  assert_eq!(choose(kept(3)), Some((CascadeDraw::Banded(0, 3), true)));
  assert_eq!(
    choose(CascadeSplitState {
      is_swayed: false,
      sweep: Some(3),
      due: 7,
      ..kept(0)
    }),
    Some((CascadeDraw::Banded(3, 7), true)),
    "a sweep under way finishes"
  );
  assert_eq!(
    choose(CascadeSplitState {
      sweep: Some(7),
      due: 7,
      ..kept(0)
    }),
    Some((CascadeDraw::Cached, true)),
    "nothing due: what moves over the kept layer"
  );
  // No kept layer yet: drawn whole into one. Casters just gone: drawn whole, which clears their shadow.
  assert_eq!(
    choose(CascadeSplitState {
      is_kept: false,
      ..kept(1)
    }),
    Some((CascadeDraw::Swaying, true))
  );
  assert_eq!(
    choose(CascadeSplitState {
      has_moving: false,
      has_drawn_moving: true,
      sweep: Some(1),
      ..kept(4)
    }),
    Some((CascadeDraw::Swaying, true))
  );
}

#[test]
fn draws_a_band_into_the_kept_layer_where_dynamic_casters_land() {
  for draw in [CascadeDraw::Banded(2, 5), CascadeDraw::Swaying, CascadeDraw::Static] {
    assert_eq!(LevelShadows::get_kept_target(draw, Some("kept"), true), Some("kept"));
    assert_eq!(
      LevelShadows::get_kept_target(draw, Some("kept"), false),
      None,
      "into its map"
    );
  }

  assert_eq!(
    LevelShadows::get_kept_target(CascadeDraw::Cached, Some("kept"), true),
    None
  );
  assert_eq!(
    LevelShadows::get_kept_target(CascadeDraw::Full, Some("kept"), true),
    None
  );
}

// The last moving caster left: the cascade is drawn once more at once, so no shadow stays behind.
#[test]
fn clears_what_moved_every_frame_once_it_leaves_the_cascade() {
  assert_eq!(
    choose(CascadeSplitState {
      has_drawn_moving: true,
      ..held()
    }),
    Some((CascadeDraw::Swaying, true))
  );
}

fn current() -> CascadeSplitState {
  CascadeSplitState {
    has_moving: true,
    has_drawn_moving: true,
    is_kept: true,
    is_dynamic_current: true,
    ..held()
  }
}

#[test]
fn composes_nothing_on_a_frame_nothing_it_drew_changed() {
  assert_eq!(choose(current()), None);
  assert_eq!(
    choose(CascadeSplitState {
      is_dynamic_current: false,
      ..current()
    }),
    Some((CascadeDraw::Cached, true)),
    "a change composes it over its kept layer, at once"
  );
}

// Current dynamic casters delay no redraw due anyway: a stale static layer, trees due, or casters gone.
#[test]
fn draws_what_the_cascade_is_otherwise_due_though_its_dynamic_casters_are_current() {
  assert_eq!(
    choose(CascadeSplitState {
      is_held: false,
      is_stale: true,
      ..current()
    }),
    Some((CascadeDraw::Static, false))
  );
  assert_eq!(
    choose(CascadeSplitState {
      is_swayed: true,
      due: 1,
      ..current()
    }),
    Some((CascadeDraw::Banded(0, 1), true))
  );
  assert_eq!(
    choose(CascadeSplitState {
      has_moving: false,
      ..current()
    }),
    Some((CascadeDraw::Swaying, true))
  );
}

fn swapped() -> CascadeSplitState {
  CascadeSplitState {
    is_stale: true,
    ..current()
  }
}

#[test]
fn waits_a_stale_far_cascade_s_turn_and_composes_its_dynamic_casters_meanwhile() {
  let changed: CascadeSplitState = CascadeSplitState {
    is_dynamic_current: false,
    ..swapped()
  };

  assert_eq!(choose(swapped()), Some((CascadeDraw::Swaying, false)));
  assert!(
    !swapped().is_cached_while_waiting(),
    "its map still shows them as they stand"
  );
  assert_eq!(choose(changed), Some((CascadeDraw::Swaying, false)));
  assert!(
    changed.is_cached_while_waiting(),
    "drawn over its kept layer while it waits"
  );
  assert_eq!(
    choose(CascadeSplitState {
      is_held: false,
      ..changed
    }),
    Some((CascadeDraw::Static, false)),
    "a fit its static layer no longer holds waits too, while its map holds it"
  );
}

#[test]
fn keeps_urgent_a_stale_cascade_its_kept_layer_cannot_stand_in_for() {
  // The static scene changed under it, so its kept layer shows an object turned movable twice.
  assert_eq!(
    choose(CascadeSplitState {
      is_held: false,
      is_changed: true,
      ..swapped()
    }),
    Some((CascadeDraw::Static, true))
  );
  assert_eq!(
    choose(CascadeSplitState {
      is_kept: false,
      ..swapped()
    }),
    Some((CascadeDraw::Swaying, true)),
    "no kept layer to draw them over"
  );
  assert_eq!(
    choose(CascadeSplitState {
      has_moving: false,
      ..swapped()
    }),
    Some((CascadeDraw::Swaying, true)),
    "their shadow left in its map"
  );
}

#[test]
fn draws_a_kept_layer_s_copy_at_the_fit_it_was_drawn_at() {
  let fit = |version: u64| {
    let mut fit: SunCascade = SunCascade::default();

    fit.version = version;
    fit
  };
  let get_fit = |draw: CascadeDraw| draw.get_fit(fit(1), fit(2), fit(3)).version;

  assert_eq!(get_fit(CascadeDraw::Cached), 3, "its last draw's");
  assert_eq!(
    get_fit(CascadeDraw::Banded(1, 2)),
    2,
    "over its static layer, at that layer's fit"
  );
  assert_eq!(get_fit(CascadeDraw::Swaying), 2);
  assert_eq!(
    get_fit(CascadeDraw::Static),
    1,
    "a new static layer at the cascade's own"
  );
}

// With must-draw work spending the budget (its kept layer's copy), a job at its deadline waits one frame more, as any
// waiting job does.
#[test]
fn bounds_a_waiting_cascade_s_turn_by_its_stagger() {
  for index in 1..RENDER_MAX_SHADOW_CASCADES {
    let stagger: u32 = 1 << index;

    for waited in 0..=stagger + 1 {
      for is_cached in [false, true] {
        let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

        scheduler.begin(0.0, &[], &[]);

        let ticket: TimeSliceTicket = scheduler.offer_waited(
          LevelShadows::get_cascade_job(index, CascadeDraw::Swaying, false),
          waited,
        );
        let cached: Option<TimeSliceTicket> =
          is_cached.then(|| scheduler.offer(LevelShadows::get_cascade_job(index, CascadeDraw::Cached, true)));

        scheduler.grant();

        assert!(cached.is_none_or(|cached| scheduler.is_granted(cached)));
        assert_eq!(
          scheduler.is_granted(ticket),
          waited >= stagger + u32::from(is_cached),
          "cascade {index} waited {waited}"
        );
      }
    }
  }
}

// Every state a cascade's choice reads. Dynamic casters are drawn whenever they changed, over a kept layer alone, and
// cleared once gone; only what the kept layer stands in for waits.
#[test]
fn composes_dynamic_casters_only_over_a_kept_layer_in_every_state() {
  for bits in 0..1_u32 << 8 {
    for sweep in [None, Some(2)] {
      for due in [1, 2, 5] {
        let is = |bit: u32| bits & (1 << bit) != 0;
        let state: CascadeSplitState = CascadeSplitState {
          has_moving: is(0),
          has_drawn_moving: is(1),
          is_kept: is(2),
          is_dynamic_current: is(3),
          is_held: is(4),
          is_changed: is(5),
          is_stale: is(6),
          is_swayed: is(7),
          sweep,
          due,
        };

        if (state.is_changed && state.is_held) || !(state.is_held || state.is_stale) {
          continue;
        }

        let is_composed: bool = state.has_moving && state.is_kept;
        let chosen: Option<(CascadeDraw, bool)> = state.choose();

        if is_composed && !state.is_dynamic_current {
          assert!(chosen.is_some(), "{state:?}");
        }

        match chosen {
          Some((CascadeDraw::Banded(first, last), _)) => {
            assert!(
              !state.is_stale && (is_composed || !(state.has_moving || state.has_drawn_moving)),
              "{state:?}"
            );
            assert!(
              first == state.sweep.unwrap_or(0) && last == due && first < last,
              "{state:?}"
            );
          }
          Some((CascadeDraw::Cached, is_urgent)) => assert!(is_composed && is_urgent, "{state:?}"),
          Some((CascadeDraw::Static | CascadeDraw::Swaying, false)) if state.has_moving || state.has_drawn_moving => {
            assert!(is_composed && !state.is_changed, "{state:?}");
          }
          _ => {}
        }

        if state.has_drawn_moving && !state.has_moving {
          assert!(
            matches!(chosen, Some((CascadeDraw::Static | CascadeDraw::Swaying, true))),
            "{state:?}"
          );
        }
      }
    }
  }
}

type SimulatedLayer = [Option<(u64, u32)>; SWEEP_SLICES as usize];

// A far cascade through four seconds of wind at 120 frames a second with no budget, its trees swept 30 times a second,
// its casters changing every seven frames, and its layer, camera and scene changing under it.
//
// On every frame the map is its kept layer with the current casters, at the fit the layer was drawn at. A sweep redraws
// every slice at that fit within its interval, at most `SWEEP_MOST` a frame, and no turn waits past its stagger.
#[test]
fn composes_a_far_cascade_s_map_from_its_kept_layer_through_sweeps_and_waits() {
  let Some(context) = create_test_context("to hold a cascade") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let index: usize = 3;
  let mut cascade: ShadowCascadeView = ShadowCascadeView::new(device, &layout, index);
  let fit = |version: u64| {
    let mut fit: SunCascade = SunCascade::default();

    fit.version = version;
    fit
  };
  let mut current: SunCascade = fit(1);
  // Model of the static layer by its fit, the kept layer and map, and the casters over the map by fit and state.
  let mut static_layer: Option<u64> = None;
  let mut kept: SimulatedLayer = [None; SWEEP_SLICES as usize];
  let mut map: SimulatedLayer = [None; SWEEP_SLICES as usize];
  let mut overlay: Option<(u64, usize)> = None;
  let (mut is_left, mut is_changed, mut contents): (bool, bool, usize) = (false, false, 0);
  let interval: f32 = 1.0 / 30.0;
  let (mut swept_from, mut sweeps): (u32, u32) = (0, 0);
  let (mut slices_kept, mut cached_waiting, mut waited_most): (u32, u32, u32) = (0, 0, 0);

  for frame in 0..480_u32 {
    let time: LevelTime = at(f64::from(frame) / 120.0);
    let has_moving: bool = !(150..200).contains(&frame);
    let moved: usize = (frame / 7) as usize;

    match frame {
      60 => {
        current = fit(2);
        cascade.static_fit = current;
        cascade.static_layer = 5;
        static_layer = Some(2);
      }
      260 => is_left = true,
      330 => {
        is_changed = true;
        contents += 1;
      }
      _ => {}
    }

    let sway: ShadowSway<'_> = ShadowSway {
      amplitude: 1.0,
      reach: 20.0,
      time,
      places: &[],
    };
    let is_held: bool = cascade.drawn_static.is_some() && !is_changed;
    let (started, first): (LevelTime, u32) = cascade.sway_sweep.unwrap_or((time, 0));
    let state: CascadeSplitState = CascadeSplitState {
      has_moving,
      has_drawn_moving: cascade.has_drawn_moving,
      is_kept: cascade.is_kept,
      is_dynamic_current: LevelShadows::is_dynamic_current(
        cascade.drawn_dynamic.as_ref(),
        [movable()].into_iter().filter(|_| has_moving),
        |since| since != moved,
      ),
      is_held,
      is_changed,
      is_stale: cascade.drawn.is_none() || !is_held || cascade.is_swapped() || is_left,
      is_swayed: sway.is_redrawn_every(20.0, 0.1, cascade.drawn_at, interval),
      sweep: cascade.sway_sweep.map(|(_, next)| next),
      due: sway.get_swept(started, interval, SWEEP_SLICES).min(first + SWEEP_MOST),
    };
    let chosen: Option<(CascadeDraw, bool)> = state.choose();

    if chosen.is_none() {
      cascade.turn.rest();
    }

    // As the offer and the commit take it: its own draw, else its kept layer's copy where offered beside it.
    let drawn: Option<CascadeDraw> = chosen.and_then(|(draw, is_urgent)| {
      let is_now: bool = is_urgent || cascade.drawn.is_none();
      let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

      scheduler.begin(0.0, &[], &[]);

      cascade
        .turn
        .offer(&mut scheduler, LevelShadows::get_cascade_job(index, draw, is_now));

      let cached: Option<TimeSliceTicket> = (!is_now && state.is_cached_while_waiting())
        .then(|| scheduler.offer(LevelShadows::get_cascade_job(index, CascadeDraw::Cached, true)));

      scheduler.grant();

      if cascade.turn.take(&scheduler) > 0 {
        return Some(draw);
      }

      waited_most = waited_most.max(cascade.turn.get_waited());

      let drawn: Option<CascadeDraw> = cached
        .filter(|cached| scheduler.is_granted(*cached))
        .map(|_| CascadeDraw::Cached);

      cached_waiting += u32::from(drawn.is_some());

      drawn
    });

    if let Some(drawn) = drawn {
      let at_fit: SunCascade = drawn.get_fit(current, cascade.static_fit, cascade.drawn_fit);
      let is_kept_target: bool = LevelShadows::get_kept_target(drawn, Some(()), has_moving).is_some();
      let target: &mut SimulatedLayer = if is_kept_target { &mut kept } else { &mut map };

      match drawn {
        CascadeDraw::Static | CascadeDraw::Swaying => {
          if drawn == CascadeDraw::Static {
            static_layer = Some(at_fit.version);
          }

          assert_eq!(
            static_layer,
            Some(at_fit.version),
            "frame {frame}: trees over the static layer at its fit"
          );
          *target = [Some((at_fit.version, frame)); SWEEP_SLICES as usize];
        }
        CascadeDraw::Banded(first, last) => {
          assert_eq!(
            static_layer,
            Some(at_fit.version),
            "frame {frame}: a slice over the static layer at its fit"
          );
          assert!(
            last - first <= SWEEP_MOST,
            "frame {frame}: at most {SWEEP_MOST} slices a frame"
          );

          if first == 0 {
            swept_from = frame;
          }

          for slice in &mut target[first as usize..last as usize] {
            *slice = Some((at_fit.version, frame));
          }

          if last == SWEEP_SLICES {
            assert!(
              target
                .iter()
                .all(|rows| rows.is_some_and(|(version, at)| version == at_fit.version && at >= swept_from)),
              "frame {frame}: a sweep redraws every slice"
            );
            assert!(
              frame - swept_from <= 120 / 30,
              "frame {frame}: a sweep within its interval"
            );
            sweeps += 1;
          }

          slices_kept += u32::from(is_kept_target);
        }
        CascadeDraw::Cached => {}
        CascadeDraw::Full => unreachable!("a split cascade is never drawn whole"),
      }

      if is_kept_target || drawn == CascadeDraw::Cached {
        map = kept;
        overlay = Some((at_fit.version, moved));
      } else if !matches!(drawn, CascadeDraw::Banded(..)) {
        overlay = None;
      }

      cascade.note_drawn(drawn, at_fit, contents, time, (has_moving, true));
      cascade.drawn_dynamic = cascade.has_drawn_moving.then(|| (moved, vec![DrawableKind::Movable]));

      if matches!(drawn, CascadeDraw::Banded(_, SWEEP_SLICES)) {
        assert_eq!(
          cascade.drawn_at,
          at(f64::from(swept_from) / 120.0),
          "its interval runs from the sweep's start"
        );
      }

      is_left &= !matches!(drawn, CascadeDraw::Static | CascadeDraw::Swaying);
      is_changed &= drawn != CascadeDraw::Static;
    }

    if has_moving {
      let (at_fit, state): (u64, usize) = overlay.expect("its dynamic casters drawn");

      assert_eq!(state, moved, "frame {frame}: its dynamic casters as they stand");
      assert_eq!(map, kept, "frame {frame}: its map is its kept layer under them");
      assert!(
        kept
          .iter()
          .all(|rows| rows.is_some_and(|(version, _)| version == at_fit)),
        "frame {frame}: at the fit its kept layer was drawn at"
      );
    } else {
      assert_eq!(overlay, None, "frame {frame}: none left behind");
    }

    assert!(
      cascade.turn.get_waited() <= (1 << index) + 1,
      "frame {frame}: within its stagger"
    );
  }

  assert!(slices_kept > 0, "the sway swept into the kept layer");
  assert!(
    sweeps >= 60,
    "{sweeps} sweeps: about 30 a second between its stale draws"
  );
  assert!(
    cached_waiting > 0,
    "a waiting draw had its kept layer composed meanwhile"
  );
  assert!(waited_most > 1, "a stale draw waited its turn");
}

fn casters(kind: DrawableKind, opacity: ShadowCasterOpacity, culling: ShadowCasterCulling) -> DynamicCasters {
  DynamicCasters {
    kind,
    opacity,
    culling,
    reach: 100.0,
    standing: 2.0,
    passes: &["0", "1", "2", "3"],
    seed: 0.05,
  }
}

fn movable() -> DynamicCasters {
  casters(
    DrawableKind::Movable,
    ShadowCasterOpacity::Opaque,
    ShadowCasterCulling::Bounds,
  )
}

fn grass() -> DynamicCasters {
  casters(
    DrawableKind::Grass,
    ShadowCasterOpacity::Translucent { strength: 0.7 },
    ShadowCasterCulling::Reach,
  )
}

#[test]
fn takes_the_translucent_casters_strength_alone() {
  assert_eq!(LevelShadows::get_translucent_strength(&[movable(), grass()]), 0.7);
  assert_eq!(LevelShadows::get_translucent_strength(&[movable()]), 0.0);
  assert_eq!(LevelShadows::get_translucent_strength(&[]), 0.0);
}

#[test]
fn keeps_dynamic_casters_current_only_while_nothing_they_drew_changed() {
  let drawn: (usize, Vec<DrawableKind>) = (7, vec![DrawableKind::Movable]);

  assert!(LevelShadows::is_dynamic_current(
    Some(&drawn),
    [movable()].into_iter(),
    |since| {
      assert_eq!(since, 7, "asked since its last draw of them");

      false
    }
  ));
  assert!(!LevelShadows::is_dynamic_current(
    Some(&drawn),
    [movable()].into_iter(),
    |_| true
  ));
  assert!(
    !LevelShadows::is_dynamic_current(None, [movable()].into_iter(), |_| false),
    "never drawn"
  );
}

#[test]
fn recomposes_a_kind_starting_or_stopping() {
  let still = |_: usize| false;

  assert!(
    !LevelShadows::is_dynamic_current(Some(&(7, Vec::new())), [movable()].into_iter(), still),
    "a kind starting to land"
  );
  assert!(
    !LevelShadows::is_dynamic_current(Some(&(7, vec![DrawableKind::Movable])), [].into_iter(), still),
    "a kind stopping, whose shadow its map still shows"
  );
}

// A moved caster is redrawn by exactly the cascades whose box held it before or holds it now: three boxes north, east
// and south, the caster going from north to east.
#[test]
fn recomposes_every_cascade_a_moved_caster_s_old_or_new_sphere_reaches_and_no_other() {
  let mut log: StaticChangeLog = StaticChangeLog::default();
  let drawn: (usize, Vec<DrawableKind>) = (log.get_count(), vec![DrawableKind::Movable]);

  log.note(Vec4::new(0.0, 0.0, -50.0, 1.0));
  log.note(Vec4::new(50.0, 0.0, 0.0, 1.0));

  let is_current = |heading: f32| {
    let frustum: CameraFrustum = camera(Vec3::ZERO, (heading, 0.0), 30.0).get_frustum();

    LevelShadows::is_dynamic_current(Some(&drawn), [movable()].into_iter(), |since| {
      log.is_changed_since(since, |sphere| frustum.reaches(sphere))
    })
  };

  assert!(!is_current(0.0), "where it left");
  assert!(!is_current(90.0), "where it went");
  assert!(is_current(180.0), "nowhere it stood");
}

#[test]
fn forgets_its_dynamic_casters_when_abandoned_released_or_its_static_layer_forgotten() {
  let Some(context) = create_test_context("to hold a cascade") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let mut cascade: ShadowCascadeView = ShadowCascadeView::new(device, &layout, 1);
  let drawn: Option<(usize, Vec<DrawableKind>)> = Some((3, vec![DrawableKind::Movable]));

  cascade.drawn_dynamic.clone_from(&drawn);
  cascade.abandon();
  assert_eq!(cascade.drawn_dynamic, None, "a frame not submitted");

  cascade.drawn_dynamic.clone_from(&drawn);
  cascade.forget_static(1);
  assert_eq!(cascade.drawn_dynamic, None, "its static layer forgotten");

  cascade.drawn_dynamic.clone_from(&drawn);
  cascade.release(1);
  assert_eq!(cascade.drawn_dynamic, None, "released");
}

// A swapped-in static layer shows only once the map is drawn over it, so the cascade is redrawn until then.
#[test]
fn names_the_static_layer_its_map_was_drawn_over() {
  let Some(context) = create_test_context("to hold a cascade") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let mut cascade: ShadowCascadeView = ShadowCascadeView::new(device, &layout, 2);
  let fit: SunCascade = SunCascade::default();
  let draw = |cascade: &mut ShadowCascadeView, draw: CascadeDraw| {
    cascade.note_drawn(draw, fit, 1, LevelTime::default(), (true, true));
  };

  assert_eq!(cascade.shown_static, None, "never drawn");
  assert!(!cascade.is_swapped());

  draw(&mut cascade, CascadeDraw::Static);
  assert_eq!(cascade.shown_static, Some(2));

  cascade.static_layer = 4;
  assert!(cascade.is_swapped(), "its map yet to show it");

  draw(&mut cascade, CascadeDraw::Cached);
  assert_eq!(cascade.shown_static, Some(2), "its kept layer copied");
  assert!(cascade.is_swapped());

  draw(&mut cascade, CascadeDraw::Swaying);
  assert_eq!(cascade.shown_static, Some(4));
  assert!(!cascade.is_swapped());

  draw(&mut cascade, CascadeDraw::Full);
  assert_eq!(cascade.shown_static, None, "drawn whole, over none");

  draw(&mut cascade, CascadeDraw::Static);
  cascade.abandon();
  assert_eq!(cascade.shown_static, None, "a frame not submitted");
}

// The grass's cards beside a map leave its own draws unchanged: no cascade is drawn and no layer kept for them, and
// each cascade they land in names its own translucent layer.
#[test]
fn draws_translucent_casters_beside_the_maps_they_shadow() {
  let bare: Vec<Flown> = fly(&[], None);
  let grassy: Vec<Flown> = fly(&[grass()], None);

  assert_eq!(bare.len(), grassy.len());

  for (frame, (bare, grassy)) in bare.iter().zip(&grassy).enumerate() {
    assert_eq!(bare.matrices, grassy.matrices, "frame {frame}: drawn at the same fits");
    assert_eq!(
      bare.translucent_layers,
      [ShadowUniform::NO_LAYER; RENDER_MAX_SHADOW_CASCADES]
    );
    assert_eq!(
      grassy.translucent_layers[0],
      SunShadowMaps::TRANSLUCENT_FROM,
      "frame {frame}: the nearest cascade shades the grass at the eye"
    );
  }
}

// At 0.35 m a frame the nearest cascade strays past the 1.25 m its map holds every fourth frame. It never waits its
// turn, so asking ahead would only draw it more often.
#[test]
fn the_nearest_cascade_is_drawn_again_only_once_its_map_holds_no_more() {
  let flown: Vec<Flown> = fly(&[], None);
  let moved: usize = flown
    .windows(2)
    .filter(|frames| frames[0].matrices[0] != frames[1].matrices[0])
    .count();

  assert!(
    moved <= flown.len() / 3,
    "drawn at a new fit on {moved} of {} frames",
    flown.len()
  );
  assert!(flown.is_empty() || moved > 0);
}

// The layer is sampled by its map's matrix, so grass left at an old fit would stand beside its tufts.
#[test]
fn draws_a_translucent_layer_again_whenever_its_map_moves() {
  let flown: Vec<Flown> = fly(&[grass()], None);
  let mut rested: usize = 0;

  for (frame, frames) in flown.windows(2).enumerate() {
    let is_drawn: bool = frames[1].translucents.contains(&0);

    assert!(
      is_drawn || frames[0].matrices[0] == frames[1].matrices[0],
      "frame {}: its map moved",
      frame + 1
    );
    rested += usize::from(!is_drawn);
  }

  assert!(
    flown.is_empty() || rested > flown.len() / 6,
    "rested on {rested} frames"
  );
}

#[test]
fn draws_the_translucent_layers_of_an_abandoned_frame_again() {
  // Neighbouring frames, so each cascade's turn is lost once.
  for abandoned in [101, 102] {
    let flown: Vec<Flown> = fly(&[grass()], Some(abandoned));

    if let [lost, next] = flown.get(abandoned..abandoned + 2).unwrap_or_default() {
      assert!(!lost.translucents.is_empty());
      assert!(
        lost.translucents.iter().all(|index| next.translucents.contains(index)),
        "frame {abandoned}: lost {:?}, then drew {:?}",
        lost.translucents,
        next.translucents
      );
    }
  }
}

struct Flown {
  matrices: [Mat4; RENDER_MAX_SHADOW_CASCADES],
  translucent_layers: [u32; RENDER_MAX_SHADOW_CASCADES],
  translucents: Vec<usize>,
}

fn fly(casters: &[DynamicCasters], abandoned: Option<usize>) -> Vec<Flown> {
  let mut flown: Vec<Flown> = Vec::new();

  let Some(context) = create_test_context("to hold the cascades") else {
    return flown;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let statics: StaticScene = StaticScene::new(device, queue);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let mut shadows: LevelShadows = LevelShadows::default();

  shadows.prepare(device, Some(256));

  for frame in 0..600_u32 {
    let view: CameraView = camera(Vec3::new(0.0, 0.0, frame as f32 * -0.35), (0.0, 10.0), 67.5);
    let shadow: ShadowFrame<'_> = ShadowFrame {
      scene: &statics,
      camera: &view,
      settings: &settings,
      sun_direction: Vec3::new(0.3, -1.0, 0.2),
      foliage_strength: 1.0,
      is_sunlit: true,
      switches: Vec4::ONE,
      sway: ShadowSway {
        amplitude: 1.0,
        reach: 20.0,
        time: at(f64::from(frame) / 120.0),
        places: &[],
      },
      casters,
    };
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    scheduler.begin(1000.0, &[], &[]);
    shadows.prepare_cascades(device, &layout, &shadow, &mut scheduler);
    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());
    shadows.commit_cascades(&mut encoder, &shadow, (&scheduler, &mut culls));

    flown.push(Flown {
      matrices: shadows.get_values().matrices,
      translucent_layers: shadows.get_values().translucent_layers.to_array(),
      translucents: shadows.get_drawn_translucents().to_vec(),
    });

    if abandoned == Some(frame as usize) {
      shadows.abandon_frame();
    }
  }

  flown
}

fn fit_cascades(direction: Vec3) -> [SunCascade; RENDER_MAX_SHADOW_CASCADES] {
  let view: CameraView = camera(Vec3::ZERO, (0.0, 10.0), 67.5);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut rays: SunViewRays = SunViewRays::new(&view);

  std::array::from_fn(|index| {
    let mut cascade: SunCascade = SunCascade::default();

    cascade.fit(
      &view,
      &mut rays,
      SunAim::at(direction.normalize()),
      settings.get_cascade_width(index),
      2048,
      create_extent(1000.0),
    );

    cascade
  })
}

fn create_extent(along: f32) -> SunLevelExtent {
  SunLevelExtent {
    along: StaticDepthRange {
      nearest: -along,
      farthest: along,
    },
    up: StaticDepthRange {
      nearest: 0.0,
      farthest: f32::INFINITY,
    },
  }
}

fn land(cascades: &[SunCascade; RENDER_MAX_SHADOW_CASCADES], bounds: &[Vec4]) -> [bool; RENDER_MAX_SHADOW_CASCADES] {
  std::array::from_fn(|index| {
    LevelShadows::is_cast_into(
      &[MovableShadowCasters::get_frustum(&cascades[index].view)],
      bounds.iter().copied(),
    )
  })
}

fn on_map(cascade: &SunCascade, (x, y): (f32, f32)) -> Vec3 {
  cascade
    .view
    .get_view_projection()
    .inverse()
    .project_point3(Vec3::new(x, y, 0.5))
}

const HIGH_SUN: Vec3 = Vec3::new(0.2, -1.0, 0.1);
const LOW_SUN: Vec3 = Vec3::new(1.0, -0.15, 0.0);

#[test]
fn lands_no_caster_where_none_stands_or_every_one_stands_past_the_last_cascade() {
  let cascades: [SunCascade; RENDER_MAX_SHADOW_CASCADES] = fit_cascades(HIGH_SUN);

  assert_eq!(land(&cascades, &[]), [false; 4]);
  assert_eq!(
    land(
      &cascades,
      &[Vec4::new(3000.0, 0.0, 0.0, 1.0), Vec4::new(0.0, 0.0, 4000.0, 1.0)]
    ),
    [false; 4]
  );
}

// A caster up-sun of any point of a cascade's map, however far, lands in the cascade.
#[test]
fn lands_every_caster_whose_shadow_can_fall_in_a_cascade() {
  for sun in [HIGH_SUN, LOW_SUN] {
    let cascades: [SunCascade; RENDER_MAX_SHADOW_CASCADES] = fit_cascades(sun);

    for (index, cascade) in cascades.iter().enumerate() {
      for x in [-0.95, -0.5, 0.0, 0.5, 0.95] {
        for y in [-0.95, -0.5, 0.0, 0.5, 0.95] {
          let caster: Vec3 = on_map(cascade, (x, y)) - sun.normalize() * 30.0;

          assert!(
            land(&cascades, &[caster.extend(0.5)])[index],
            "cascade {index} under {sun}, map point {x}, {y}"
          );
        }
      }
    }
  }
}

// At low sun a caster 150 m up-sun and 22 m up, far past the nearest cascade's width, still shades a point that cascade
// shows.
#[test]
fn lands_a_caster_far_outside_the_nearest_cascade_whose_shadow_falls_in_it() {
  let cascades: [SunCascade; RENDER_MAX_SHADOW_CASCADES] = fit_cascades(LOW_SUN);
  let receiver: Vec3 = on_map(&cascades[0], (0.0, 0.0));
  let caster: Vec3 = receiver - LOW_SUN.normalize() * 150.0;

  assert!(caster.length() > 100.0);
  assert!(land(&cascades, &[caster.extend(1.0)])[0]);
}

#[test]
fn lands_a_caster_flying_past_the_level_towards_the_sun() {
  for sun in [HIGH_SUN, LOW_SUN] {
    let cascades: [SunCascade; RENDER_MAX_SHADOW_CASCADES] = fit_cascades(sun);

    for (index, cascade) in cascades.iter().enumerate() {
      let over: Vec3 = on_map(cascade, (0.0, 0.0)) - sun.normalize() * 2000.0;
      let beside: Vec3 = on_map(cascade, (1.8, 0.0)) - sun.normalize() * 2000.0;

      assert!(
        land(&cascades, &[over.extend(0.5)])[index],
        "cascade {index} under {sun}"
      );
      assert!(
        !land(&cascades, &[beside.extend(0.5)])[index],
        "beside cascade {index} under {sun}"
      );
    }
  }
}

// A point in the nearest cascade's blend band is shaded by it and the next, so a caster over it lands in both.
#[test]
fn lands_a_caster_over_a_blend_band_in_both_cascades_it_blends() {
  let cascades: [SunCascade; RENDER_MAX_SHADOW_CASCADES] = fit_cascades(HIGH_SUN);
  let next: CameraFrustum = cascades[1].view.get_frustum();
  let band: Vec3 = [(0.9, 0.0), (-0.9, 0.0), (0.0, 0.9), (0.0, -0.9)]
    .into_iter()
    .map(|at| on_map(&cascades[0], at))
    .find(|point| next.reaches(point.extend(0.0)))
    .expect("the next cascade covers some of the nearest one's edge");
  let caster: Vec3 = band - HIGH_SUN.normalize() * 20.0;
  let landed: [bool; RENDER_MAX_SHADOW_CASCADES] = land(&cascades, &[caster.extend(0.5)]);

  assert!(landed[0] && landed[1], "{landed:?}");
}

// A caster past the nearest map's side can be drawn by no fit of it, so it skips that cascade.
#[test]
fn lands_no_caster_in_a_cascade_its_map_cannot_show() {
  let cascades: [SunCascade; RENDER_MAX_SHADOW_CASCADES] = fit_cascades(HIGH_SUN);
  let caster: Vec3 = on_map(&cascades[0], (1.8, 0.0));

  let nearest: CameraFrustum = cascades[0].view.get_frustum();
  let seeing: CameraFrustum = camera(caster + Vec3::Z * 10.0, (0.0, 0.0), 60.0).get_frustum();

  assert!(!land(&cascades, &[caster.extend(0.5)])[0]);
  assert!(
    LevelShadows::is_cast_into(&[nearest, seeing], [caster.extend(0.5)]),
    "drawn at another fit too, it lands where any of them shows it"
  );
}

// A far cascade whose map still holds waits its stagger; after a cut it is drawn at once with all its layers dropped,
// so none shows the old place.
#[test]
fn draws_every_cascade_at_once_after_a_cut() {
  let Some(context) = create_test_context("to hold a cascade") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);

  for index in 1..RENDER_MAX_SHADOW_CASCADES {
    let mut cascade: ShadowCascadeView = ShadowCascadeView::new(device, &layout, index);
    let mut fit: SunCascade = SunCascade::default();
    let view: CameraView = camera(Vec3::ZERO, (0.0, 10.0), 60.0);

    fit.fit(
      &view,
      &mut SunViewRays::new(&view),
      SunAim::at(Vec3::new(0.3, -1.0, 0.2)),
      40.0 * (1_u32 << index) as f32,
      2048,
      create_extent(200.0),
    );

    cascade.cascade = fit;
    cascade.drawn = Some((fit.version, 0));
    cascade.drawn_fit = fit;
    cascade.drawn_static = Some(0);
    cascade.is_kept = true;
    cascade.prefetch = Some(ShadowPrefetch {
      fit,
      contents: 0,
      bands: 2,
      turn: TimeSliceTurn::default(),
    });

    assert!(
      !LevelShadows::is_drawn_now(index, &cascade, true, false),
      "cascade {index} waits"
    );

    cascade.cut();

    assert!(
      LevelShadows::is_drawn_now(index, &cascade, true, false),
      "cascade {index} after a cut"
    );
    assert!(cascade.drawn_static.is_none() && !cascade.is_kept && cascade.prefetch.is_none());
  }
}

#[test]
fn a_stray_tells_how_soon_its_map_stops_holding() {
  let mut stray: CascadeStray = CascadeStray::default();

  assert_eq!(stray.follow(0.0), None, "standing");
  assert_eq!(stray.follow(0.25), Some(4));
  assert_eq!(stray.follow(0.5), Some(3));
  assert_eq!(stray.follow(0.5), None, "standing again");
  assert_eq!(stray.follow(0.9), Some(1), "past it the next frame");
  assert_eq!(stray.follow(0.6), None, "coming back");
  assert_eq!(stray.follow(f32::INFINITY), Some(1), "never held");
  assert_eq!(stray.follow(f32::INFINITY), None, "no further");

  let mut slow: CascadeStray = CascadeStray::default();

  assert_eq!(slow.follow(1e-12), Some(u32::MAX), "too slow to count the frames of");
}

// Trees kept about the camera's view are requested again while the view still lies within them, however narrow its
// lens, once most of the extra width is used up.
#[test]
fn a_turning_view_stays_within_the_trees_kept_for_it_until_they_are_drawn_anew() {
  const STEP: f32 = 0.2;

  for lens in [10.0, 40.0, 67.5, 90.0] {
    for (across, down) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.7, 0.7)] {
      let kept: CameraView = camera(Vec3::ZERO, (30.0, 0.0), lens);
      let planes: [Vec4; 6] = StaticsFeature::get_receivers(&kept);
      let mut received: ReceivedViews = ReceivedViews::new(&kept);
      let mut asked: Option<f32> = None;

      for step in 1.. {
        let turned: f32 = step as f32 * STEP;
        let view: CameraView = camera(Vec3::ZERO, (30.0 + turned * across, turned * down), lens);
        let held_for: Option<u32> = received.follow(&view);

        if held_for == Some(0) {
          let asked: f32 = asked.expect("asked for ahead");

          assert!(turned - asked >= STEP, "lens {lens}: {asked} of {turned}");
          assert!(
            turned > lens * 0.1,
            "lens {lens}: {turned} degrees is no use of its widening"
          );

          break;
        }

        asked = asked.or(held_for.map(|_| turned));

        let inverse: Mat4 = view.get_view_projection().inverse();

        for corner in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
          let seen: Vec3 = inverse.project_point3(Vec3::new(corner.0, corner.1, 0.01));

          assert!(
            planes.iter().all(|plane| plane.dot(seen.extend(1.0)) >= -1e-2),
            "lens {lens}, turned {turned} by ({across}, {down}): corner {corner:?} left the trees kept"
          );
        }
      }
    }
  }
}

#[test]
fn a_view_that_moved_or_opened_its_lens_leaves_the_trees_kept_for_it() {
  let kept: CameraView = camera(Vec3::ZERO, (0.0, 0.0), 20.0);
  let follow = |view: CameraView| ReceivedViews::new(&kept).follow(&view);

  assert_eq!(follow(kept), None);
  assert_eq!(follow(camera(Vec3::X * 0.5, (0.0, 0.0), 20.0)), None);
  assert_eq!(follow(camera(Vec3::X * 5.0, (0.0, 0.0), 20.0)), Some(0));
  assert_eq!(follow(camera(Vec3::ZERO, (0.0, 0.0), 10.0)), None, "a narrower lens");
  assert_eq!(
    follow(camera(Vec3::ZERO, (0.0, 0.0), 67.5)),
    Some(0),
    "back from a scope"
  );
}

// A sweep draws the trees for its current camera, so a camera turning on needs no other draw. One turning back leaves
// the drawn rows though it is near the view the map was first drawn for.
#[test]
fn a_sweep_keeps_the_trees_of_its_rows_for_the_view_it_drew_them_at() {
  let look = |heading: f32| camera(Vec3::ZERO, (heading, 0.0), 67.5);
  let is_left = |received: &ReceivedViews, heading: f32| received.clone().follow(&look(heading)) == Some(0);
  let mut received: ReceivedViews = ReceivedViews::new(&look(0.0));

  received.note_swept(&look(9.0), (0, SWEEP_SLICES / 2));
  assert!(is_left(&received, 18.0), "the rows not swept yet");

  received.note_swept(&look(9.0), (SWEEP_SLICES / 2, SWEEP_SLICES));
  assert!(!is_left(&received, 18.0), "every row swept");
  assert!(is_left(&received, -9.0), "back past the first view");

  received.note_swept(&look(-9.0), (0, 1));
  assert!(is_left(&received, -9.0), "one slice of the next sweep");

  received.note_swept(&look(-9.0), (1, SWEEP_SLICES));
  assert!(!is_left(&received, -9.0), "every slice of it");
}

// A map drawn anew before it stops holding does not count where its next static layer, drawn ahead, is ready in time.
#[test]
fn a_cascade_is_renewed_only_where_its_next_layer_comes_too_late() {
  let Some(context) = create_test_context("to hold a cascade") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let mut cascade: ShadowCascadeView = ShadowCascadeView::new(device, &layout, 2);
  let fit_moved = |cascade: &mut ShadowCascadeView, share: f32| {
    let view: CameraView = camera(Vec3::X * 160.0 / 16.0 * share, (0.0, 10.0), 60.0);

    cascade.cascade.fit(
      &view,
      &mut SunViewRays::new(&view),
      SunAim::at(Vec3::NEG_Y),
      160.0,
      2048,
      create_extent(200.0),
    );
  };

  fit_moved(&mut cascade, 0.0);
  cascade.note_drawn(CascadeDraw::Static, cascade.cascade, 0, at(0.0), (false, false));

  // Each case: how far the fit strayed by the frame before, the bands of its next layer drawn, and the frames expected.
  for (before, bands, held_for) in [
    (0.3, None, None),
    (0.5, None, Some(2)),
    (0.7, None, Some(1)),
    (0.5, Some(BANDS - 1), None),
    (0.5, Some(BANDS - 2), Some(2)),
    (0.7, Some(BANDS - 1), Some(1)),
  ] {
    fit_moved(&mut cascade, before);
    cascade.follow_stray();
    fit_moved(&mut cascade, before + 0.2);
    cascade.prefetch = bands.map(|bands| ShadowPrefetch {
      fit: cascade.cascade,
      contents: 0,
      bands,
      turn: TimeSliceTurn::default(),
    });

    assert_eq!(cascade.follow_stray(), held_for, "strayed {before}, {bands:?} bands");
  }
}

/// How the nearest cascade is drawn while the farther ones are watched through a turn.
#[derive(Clone, Copy, PartialEq)]
enum NearestDraw {
  EveryFrame,
  OnceOver,
  OnceOverAnnounced,
}

/// Cascades drawn on each frame of a turn of `pace` degrees a frame, the farther ones asked for ahead (`is_ahead`) or
/// once they must be drawn.
fn turn_cascades(
  device: &wgpu::Device,
  pace: f32,
  is_ahead: bool,
  nearest: NearestDraw,
) -> Vec<[bool; RENDER_MAX_SHADOW_CASCADES]> {
  const FRAMES: u32 = 240;
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut cascades: [ShadowCascadeView; RENDER_MAX_SHADOW_CASCADES] =
    std::array::from_fn(|index| ShadowCascadeView::new(device, &layout, index));

  (0..FRAMES)
    .map(|frame| {
      let view: CameraView = camera(Vec3::ZERO, (frame as f32 * pace, 10.0), 67.5);
      let mut rays: SunViewRays = SunViewRays::new(&view);

      scheduler.begin(0.5, &[], &[]);
      // A small job that is always late.
      scheduler.offer_waited(TimeSliceJob::new_waiting(&["light shadows"], 0.01, 1.0, 8), 10);

      for (index, cascade) in cascades.iter_mut().enumerate() {
        cascade.cascade.fit(
          &view,
          &mut rays,
          SunAim::at(HIGH_SUN.normalize()),
          settings.get_cascade_width(index),
          2048,
          create_extent(1000.0),
        );

        let stray: Option<u32> = cascade.follow_stray();
        let is_over: bool = cascade.drawn.is_none() || !cascade.cascade.is_held_by(&cascade.drawn_fit);
        let held_for: Option<u32> = stray.filter(|_| is_ahead && index > 0);
        let is_now: bool = match index {
          0 => nearest == NearestDraw::EveryFrame || is_over,
          _ => LevelShadows::is_drawn_now(index, cascade, true, false),
        };

        if index == 0 && !is_over && nearest == NearestDraw::OnceOverAnnounced {
          LevelShadows::expect_redraw(index, stray, &mut scheduler);
        }

        if is_now || held_for.is_some() {
          cascade.turn.offer(
            &mut scheduler,
            LevelShadows::get_cascade_job(index, CascadeDraw::Static, is_now).with_hard_deadline(held_for),
          );
        } else {
          cascade.turn.rest();
        }
      }

      scheduler.grant();

      cascades.each_mut().map(|cascade| {
        let is_drawn: bool = cascade.turn.take(&scheduler) > 0;

        if is_drawn {
          cascade.note_drawn(CascadeDraw::Static, cascade.cascade, 0, at(0.0), (false, false));
        }

        is_drawn
      })
    })
    .collect()
}

/// Farther cascades drawn on a frame.
fn count_farther(drawn: &[bool; RENDER_MAX_SHADOW_CASCADES]) -> usize {
  drawn[1..].iter().filter(|is_drawn| **is_drawn).count()
}

// A turning camera strays the far cascades past their maps together. Asked for ahead, their redraws share a frame less
// than half as often, at little extra cost.
#[test]
fn cascades_strayed_together_seldom_share_a_frame() {
  let Some(context) = create_test_context("to hold the cascades") else {
    return;
  };

  for pace in [0.3, 0.7, 1.1, 1.6, 2.0] {
    // The nearest drawn at once every frame stands for the other work of a turn.
    let turn = |is_ahead: bool| turn_cascades(&context.device, pace, is_ahead, NearestDraw::EveryFrame);
    let ahead: Vec<usize> = turn(true).iter().map(count_farther).collect();
    let late: Vec<usize> = turn(false).iter().map(count_farther).collect();
    let count_shared = |drawn: &[usize]| drawn.iter().skip(1).filter(|drawn| **drawn > 1).count();

    let (shared, late_shared): (usize, usize) = (count_shared(&ahead), count_shared(&late));
    let (drawn, late_drawn): (usize, usize) = (ahead.iter().sum(), late.iter().sum());

    assert!(
      shared * 2 < late_shared,
      "{pace} degrees a frame: {shared} frames drew several, {late_shared} once they must"
    );
    assert!(
      drawn * 10 <= late_drawn * 11,
      "{pace} degrees a frame: {drawn} draws, {late_drawn} once they must"
    );
  }
}

// Past 1.1 degrees a frame the redraws leave too few free frames to move one to.
#[test]
fn a_farther_cascade_seldom_redraws_beside_an_announced_nearest_one() {
  let Some(context) = create_test_context("to hold the cascades") else {
    return;
  };
  // Frames that drew the nearest and a farther one, and the farther ones drawn.
  let count = |pace: f32, nearest: NearestDraw| -> (usize, usize) {
    let turn: Vec<[bool; RENDER_MAX_SHADOW_CASCADES]> = turn_cascades(&context.device, pace, true, nearest);
    let met: usize = turn
      .iter()
      .skip(1)
      .filter(|drawn| drawn[0] && count_farther(drawn) > 0)
      .count();

    (met, turn.iter().map(count_farther).sum())
  };

  for (pace, is_free) in [(0.3, true), (0.7, true), (1.1, true), (1.6, false), (2.0, false)] {
    let (met, drawn): (usize, usize) = count(pace, NearestDraw::OnceOver);
    let (announced_met, announced_drawn): (usize, usize) = count(pace, NearestDraw::OnceOverAnnounced);

    assert!(
      announced_met <= met && (!is_free || announced_met <= 5),
      "{pace} degrees a frame: {announced_met} frames drew both, {met} unannounced"
    );
    assert!(
      announced_drawn * 20 <= drawn * 21,
      "{pace} degrees a frame: {announced_drawn} draws, {drawn} unannounced"
    );
  }
}
