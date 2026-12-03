use xrf_math::glam;
use xrf_math::glam::{Vec3, Vec4};

use crate::camera::camera_frustum::CameraFrustum;
use crate::camera::camera_view::CameraView;
use crate::contract::feature::lighting::render_shadow_settings::{
  RENDER_MAX_SHADOW_CASCADES, RENDER_MAX_SHADOW_FILTER, RenderShadowSettings,
};
use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::cascade_split_state::CascadeSplitState;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::level_shadows::LevelShadows;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_update_mode::ShadowUpdateMode;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::lighting::sun::sun_view_rays::SunViewRays;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::static_scene::static_change_log::StaticChangeLog;
use crate::tests::support::test_context::create_test_context;

/// A camera at `position` looking along `heading` degrees about the up axis and `pitch` degrees down, through `fov`.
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

/// A far cascade keeping a static layer that still holds, drawn and nothing due.
fn held(index: usize) -> CascadeSplitState {
  CascadeSplitState {
    index,
    is_held: true,
    can_wait: true,
    ..CascadeSplitState::default()
  }
}

fn choose(state: CascadeSplitState) -> Option<(CascadeDraw, bool)> {
  state.choose(&mut false)
}

#[test]
fn draws_nothing_while_the_static_layer_holds_and_nothing_sways_or_moves() {
  assert_eq!(choose(held(3)), None);
}

#[test]
fn draws_a_new_static_layer_where_the_held_one_went_stale() {
  let stale: CascadeSplitState = CascadeSplitState {
    is_held: false,
    is_stale: true,
    ..held(3)
  };

  assert_eq!(choose(stale), Some((CascadeDraw::Static, false)));
  // One swapped for the layer drawn ahead still holds: the trees are drawn over it.
  assert_eq!(
    choose(CascadeSplitState {
      is_stale: true,
      ..held(3)
    }),
    Some((CascadeDraw::Swaying, false))
  );
}

#[test]
fn sweeps_the_sway_band_by_band_at_once_on_the_near_cascades_alone() {
  let swayed = |index: usize| CascadeSplitState {
    is_swayed: true,
    ..held(index)
  };

  assert_eq!(choose(swayed(0)), Some((CascadeDraw::Banded(0), true)));
  assert_eq!(choose(swayed(3)), Some((CascadeDraw::Banded(0), false)));
  // A sweep under way finishes though the sway no longer shows.
  assert_eq!(
    choose(CascadeSplitState {
      sweep: Some(2),
      ..held(3)
    }),
    Some((CascadeDraw::Banded(2), false))
  );
}

#[test]
fn draws_what_moves_every_frame_over_the_kept_layer_while_the_trees_wait() {
  let moving: CascadeSplitState = CascadeSplitState {
    has_moving: true,
    is_kept: true,
    ..held(1)
  };

  assert_eq!(choose(moving), Some((CascadeDraw::Cached, true)));
  // Not kept yet: its trees drawn over its static layer with what moves, at once.
  assert_eq!(
    choose(CascadeSplitState {
      is_kept: false,
      ..moving
    }),
    Some((CascadeDraw::Swaying, true))
  );
}

// Two kept cascades whose trees are due in one frame: the first redraws them, the second keeps its layer a frame,
// unless it has waited its most.
#[test]
fn spreads_two_kept_cascades_tree_redraws_over_frames() {
  let swayed = |index: usize| CascadeSplitState {
    has_moving: true,
    is_kept: true,
    is_swayed: true,
    ..held(index)
  };
  let mut is_trees_taken: bool = false;

  assert_eq!(
    swayed(0).choose(&mut is_trees_taken),
    Some((CascadeDraw::Swaying, true))
  );
  assert!(is_trees_taken);
  assert_eq!(swayed(1).choose(&mut is_trees_taken), Some((CascadeDraw::Cached, true)));
  assert_eq!(
    CascadeSplitState {
      can_wait: false,
      ..swayed(1)
    }
    .choose(&mut is_trees_taken),
    Some((CascadeDraw::Swaying, true))
  );
}

// What moved every frame left the cascade: drawn once more without it, at once, so its shadow does not stay behind.
#[test]
fn clears_what_moved_every_frame_once_it_leaves_the_cascade() {
  assert_eq!(
    choose(CascadeSplitState {
      has_drawn_moving: true,
      ..held(2)
    }),
    Some((CascadeDraw::Swaying, true))
  );
}

/// A cascade kept with dynamic casters landing in it whose map still shows them as they stand.
fn current(index: usize) -> CascadeSplitState {
  CascadeSplitState {
    has_moving: true,
    has_drawn_moving: true,
    is_kept: true,
    is_dynamic_current: true,
    ..held(index)
  }
}

#[test]
fn composes_nothing_on_a_frame_nothing_it_drew_changed() {
  assert_eq!(choose(current(0)), None);
  assert_eq!(choose(current(3)), None);
  assert_eq!(
    choose(CascadeSplitState {
      is_dynamic_current: false,
      ..current(3)
    }),
    Some((CascadeDraw::Cached, true)),
    "a change composes it over its kept layer, at once"
  );
}

// Current dynamic casters hold back no redraw the rules already ask for: a stale static layer, trees due, casters gone.
#[test]
fn draws_what_the_cascade_is_otherwise_due_though_its_dynamic_casters_are_current() {
  assert_eq!(
    choose(CascadeSplitState {
      is_held: false,
      is_stale: true,
      ..current(3)
    }),
    Some((CascadeDraw::Static, true))
  );
  assert_eq!(
    choose(CascadeSplitState {
      is_swayed: true,
      can_wait: false,
      ..current(1)
    }),
    Some((CascadeDraw::Swaying, true))
  );
  assert_eq!(
    choose(CascadeSplitState {
      has_moving: false,
      ..current(2)
    }),
    Some((CascadeDraw::Swaying, true))
  );
}

fn casters(kind: DrawableKind, update: ShadowUpdateMode, culling: ShadowCasterCulling) -> DynamicCasters {
  DynamicCasters {
    kind,
    update,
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
    ShadowUpdateMode::OnChange,
    ShadowCasterCulling::Bounds,
  )
}

fn grass() -> DynamicCasters {
  casters(
    DrawableKind::Grass,
    ShadowUpdateMode::EveryFrame,
    ShadowCasterCulling::Reach,
  )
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
fn recomposes_a_kind_that_changes_every_frame_and_a_kind_starting_or_stopping() {
  let still = |_: usize| false;

  assert!(
    !LevelShadows::is_dynamic_current(Some(&(7, vec![DrawableKind::Grass])), [grass()].into_iter(), still),
    "the grass's cards change every frame"
  );
  assert!(
    !LevelShadows::is_dynamic_current(
      Some(&(7, vec![DrawableKind::Movable])),
      [grass(), movable()].into_iter(),
      still
    ),
    "a kind starting to land"
  );
  assert!(
    !LevelShadows::is_dynamic_current(
      Some(&(7, vec![DrawableKind::Grass, DrawableKind::Movable])),
      [movable()].into_iter(),
      still
    ),
    "a kind stopping, whose shadow its map still shows"
  );
}

// A moved caster is drawn again by every cascade whose box held it before or holds it now, and by no other: three
// boxes looking north, east and south, the caster going from north to east.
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

/// The default cascades fitted, nearest first, to a camera at the origin looking north and down a little, the light
/// travelling along `direction` over a level a kilometre deep each way along it.
fn fit_cascades(direction: Vec3) -> [SunCascade; RENDER_MAX_SHADOW_CASCADES] {
  let view: CameraView = camera(Vec3::ZERO, (0.0, 10.0), 67.5);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut rays: SunViewRays = SunViewRays::new(&view);

  std::array::from_fn(|index| {
    let mut cascade: SunCascade = SunCascade::default();

    cascade.fit(
      &view,
      &mut rays,
      direction.normalize(),
      settings.get_cascade_width(index),
      2048,
      Some((-1000.0, 1000.0)),
    );

    cascade
  })
}

/// Which of `cascades` a movable caster at each of `bounds` lands in.
fn land(cascades: &[SunCascade; RENDER_MAX_SHADOW_CASCADES], bounds: &[Vec4]) -> [bool; RENDER_MAX_SHADOW_CASCADES] {
  std::array::from_fn(|index| LevelShadows::is_cast_into(&[cascades[index].view.get_frustum()], bounds.iter().copied()))
}

/// The point of a cascade's map at `(x, y)` from its centre, as a share of its half width, halfway down its depth.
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

// Whatever a cascade's map shows the shadow of stands over it along the light: a caster up-sun of any point of the
// map, however far, lands in the cascade.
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

// A low sun's long shadow: a caster 150 m up-sun and 22 m up, far past the nearest cascade's width from the eye, still
// shades a point that cascade shows.
#[test]
fn lands_a_caster_far_outside_the_nearest_cascade_whose_shadow_falls_in_it() {
  let cascades: [SunCascade; RENDER_MAX_SHADOW_CASCADES] = fit_cascades(LOW_SUN);
  let receiver: Vec3 = on_map(&cascades[0], (0.0, 0.0));
  let caster: Vec3 = receiver - LOW_SUN.normalize() * 150.0;

  assert!(caster.length() > 100.0);
  assert!(land(&cascades, &[caster.extend(1.0)])[0]);
}

// A point in the nearest cascade's blend band is shaded by it and the next: a caster over it lands in both.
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

// A caster no fit of a cascade can draw lands in no draw of it: past the nearest map's side, it skips that cascade.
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

// Widths and a filter from a stored setting or a page are bounded where they are read: a width of nought made a NaN
// cascade that redrew every frame.
#[test]
fn reads_the_cascades_and_the_filter_within_their_bounds() {
  let settings: RenderShadowSettings = RenderShadowSettings {
    cascades: vec![0.0, f32::NAN, f32::INFINITY, 20.0],
    filter: 9,
    ..RenderShadowSettings::default()
  };

  assert_eq!(
    (0..5)
      .map(|index| settings.get_cascade_width(index))
      .collect::<Vec<f32>>(),
    [1.0, 1.0, 10_000.0, 20.0, 1.0]
  );
  assert_eq!(settings.get_filter(), RENDER_MAX_SHADOW_FILTER);
  assert_eq!(settings.get_reach(2), Some(1.0));
}
