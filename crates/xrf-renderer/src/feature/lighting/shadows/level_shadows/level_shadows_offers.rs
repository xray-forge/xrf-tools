use xrf_math::Aabb;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraFrustum, CameraView, RENDER_MAX_SHADOW_CASCADES};

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::cascade_split_state::CascadeSplitState;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::shadow_prefetch::ShadowPrefetch;
use crate::feature::lighting::shadows::level_shadows::{
  BAND_PASSES, BAND_WAIT_MOST, BANDED_FROM, BANDS, COPY_PASSES, COPY_SEED, CascadeOffer, CascadeRequest, CascadeSplit,
  CompositionOffer, FOLIAGE_PASSES, FOLIAGE_SEEDS, LandedCasters, LevelShadows, NEAR_BLEND, NEAR_BLENDED,
  PREFETCH_HOLD, SEEN_GRID, SEEN_SHARES, STATIC_PASSES, SUN_SHADOW_EDGE, SWEEP_MOST, SWEEP_SLICES, SWEEP_TURNS,
  SeenPoint, SplitOffer, WHOLE_PASSES, WHOLE_SEEDS,
};
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::frame::level_time::LevelTime;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::lighting::sun::static_depth_range::StaticDepthRange;
use crate::lighting::sun::sun_aim::SunAim;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::lighting::sun::sun_level_extent::SunLevelExtent;
use crate::lighting::sun::sun_view_rays::SunViewRays;
use crate::pass::view::view_binding::ViewBinding;

impl LevelShadows {
  /// Fits the first `count` cascades and offers `scheduler` their draws, their dynamic casters, and the bands of the
  /// far ones' next static layers.
  pub(super) fn offer_cascades(
    &mut self,
    device: &wgpu::Device,
    view_layout: &wgpu::BindGroupLayout,
    frame: &ShadowFrame<'_>,
    count: usize,
    scheduler: &mut TimeSliceScheduler,
  ) {
    let scene = frame.scene;
    let resolution: u32 = self.maps.as_ref().map_or(1, |maps| maps.resolution);
    let is_split: bool = self.statics.is_some();
    let blends: Vec4 = self.values.blends;
    let mut rays: SunViewRays = SunViewRays::new(frame.camera);
    let sun: Vec3 = frame.sun_direction.normalize_or_zero();
    let bounds: Vec<Aabb> = scene.list_level_bounds();
    let level: SunLevelExtent = SunLevelExtent {
      along: StaticDepthRange::from_boxes(&bounds, sun),
      up: StaticDepthRange::from_boxes(&bounds, Vec3::Y),
    };
    let shadow_length: f32 = level.get_shadow_length(sun);

    self.sun.follow(sun, frame.sway.time);

    // The turn a map holds through to last the settings' interval, where its texels allow less.
    let interval_turn: f32 = self.sun.get_held_turn(frame.settings.get_sun_interval());

    while self.cascades.len() < count.min(RENDER_MAX_SHADOW_CASCADES) {
      let index: usize = self.cascades.len();

      self.cascades.push(ShadowCascadeView::new(device, view_layout, index));
    }

    let mut sampled: Vec<Vec<SeenPoint>> = self.sample_landing(frame.camera);

    for (index, cascade) in self.cascades.iter_mut().take(count).enumerate() {
      let width: f32 = frame.settings.get_cascade_width(index);
      let aim: SunAim = self.sun.aim(
        sun,
        SunCascade::get_held_turn(width, resolution, shadow_length).max(interval_turn),
      );
      let level: SunLevelExtent = SunLevelExtent {
        along: StaticDepthRange::from_boxes(&bounds, aim.light),
        ..level
      };

      cascade
        .cascade
        .fit(frame.camera, &mut rays, aim, width, resolution, level);

      if !is_split {
        self.offers.extend(Self::offer_whole(index, cascade, frame, scheduler));

        continue;
      }

      Self::swap_prefetched(index, cascade);

      Self::land_casters(
        &mut self.dynamic,
        &mut sampled,
        frame,
        cascade,
        index,
        (index + 1 < count).then(|| blends[index]),
      );

      let has_moving: bool = self.dynamic.iter().any(|landed| landed.is_opaque_in(index));
      // The last draw of its dynamic casters still holds when nothing drawn changed within the box it drew at.
      let drawn: CameraFrustum = MovableShadowCasters::get_frustum(&cascade.drawn_fit.view);
      let is_dynamic_current: bool = Self::is_dynamic_current(
        cascade.drawn_dynamic.as_ref(),
        self
          .dynamic
          .iter()
          .filter(|landed| landed.is_opaque_in(index))
          .map(|landed| landed.casters),
        |since| scene.is_movable_changed_since(since, |sphere| drawn.reaches(sphere)),
      );
      let SplitOffer { draw, composition } = Self::offer_split(
        index,
        cascade,
        frame,
        CascadeSplit {
          has_moving,
          is_dynamic_current,
        },
        scheduler,
      );

      // Opaque dynamic casters are drawn whenever the map they land in is composed, and translucent ones on their
      // cadence or once the cascade is drawn at a new fit; each kind is offered as a job for its cost.
      let is_composed: bool =
        composition.is_some() || draw.as_ref().is_some_and(|offer| cascade.is_composed_by(offer.draw));
      let is_refitted: bool = draw
        .as_ref()
        .is_some_and(|offer| offer.fit.version != cascade.drawn_fit.version);
      let is_translucent_drawn: bool = is_refitted || self.cadence.is_due(index, cascade.drawn_translucent);

      for landed in self.dynamic.iter().filter(|landed| {
        is_translucent_drawn && landed.is_translucent_in(index) || is_composed && landed.is_opaque_in(index)
      }) {
        scheduler.offer(TimeSliceJob::new_now(
          std::slice::from_ref(&landed.casters.passes[index]),
          landed.casters.seed,
          1.0,
        ));
      }

      let is_static_offered: bool = draw.as_ref().is_some_and(|offer| offer.draw == CascadeDraw::Static);

      self.offers.extend(draw);
      self.composition_offers.extend(composition);

      if index >= BANDED_FROM {
        cascade
          .band
          .get_or_insert_with(|| ViewBinding::new(device, view_layout));

        if !is_static_offered && Self::offer_band(index, cascade, frame, scheduler) {
          self.band_offers.push(index);
        }
      }
    }
  }

  /// Samples the points of each kind's reach the camera sees, to be shaded by cascade as `sun_shadow` does.
  ///
  /// A kind that lands by its bounds has no samples.
  fn sample_landing(&self, camera: &CameraView) -> Vec<Vec<SeenPoint>> {
    self
      .dynamic
      .iter()
      .map(|landed| match landed.casters.culling {
        ShadowCasterCulling::Reach => Self::sample_seen(camera, landed.casters.reach + landed.casters.standing)
          .into_iter()
          .map(|point| SeenPoint {
            point,
            shaded_by: None,
            is_blended: false,
          })
          .collect(),
        ShadowCasterCulling::Bounds => Vec::new(),
      })
      .collect()
  }

  /// Marks which of the `dynamic` casters land in cascade `index`, which blends into the next over `blend` of its map.
  ///
  /// A kind culled by bounds lands wherever one of its casters can be drawn into the map. One culled by reach lands
  /// where the cascade is the first to shade one of its `sampled` points, or the nearer cascade blends into it there,
  /// as long as its reach covers the cascade.
  fn land_casters(
    dynamic: &mut [LandedCasters],
    sampled: &mut [Vec<SeenPoint>],
    frame: &ShadowFrame<'_>,
    cascade: &ShadowCascadeView,
    index: usize,
    blend: Option<f32>,
  ) {
    let projection: Mat4 = cascade.cascade.view.get_view_projection();
    // Every fit the cascade may draw at this frame: its own, its static layer's and its last draw's.
    let current: CameraFrustum = MovableShadowCasters::get_frustum(&cascade.cascade.view);
    let fits: [CameraFrustum; 3] = [
      current,
      cascade
        .drawn_static
        .map_or(current, |_| MovableShadowCasters::get_frustum(&cascade.static_fit.view)),
      cascade
        .drawn
        .map_or(current, |_| MovableShadowCasters::get_frustum(&cascade.drawn_fit.view)),
    ];

    for landed in dynamic
      .iter_mut()
      .filter(|landed| landed.casters.culling == ShadowCasterCulling::Bounds)
    {
      landed.cascades[index] = Self::is_cast_into(&fits, frame.scene.list_movable().map(|(_, object)| object.sphere));
    }

    for (landed, points) in dynamic.iter_mut().zip(sampled) {
      let is_reached: bool = index < Self::get_reached_count(frame.settings, landed.casters.reach);

      for seen in points {
        match (seen.shaded_by, Self::get_cascade_inset(projection, seen.point)) {
          (None, Some(inset)) => {
            landed.cascades[index] = is_reached;
            seen.shaded_by = Some(index);
            seen.is_blended = blend.is_some_and(|blend| inset < blend);
          }
          (Some(at), Some(_)) if seen.is_blended && at + 1 == index => landed.cascades[index] = is_reached,
          _ => {}
        }
      }
    }
  }

  /// Offers the draw of a cascade without a static layer, when its box moved, the scene changed under it or the sway
  /// shows.
  fn offer_whole(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    scheduler: &mut TimeSliceScheduler,
  ) -> Option<CascadeOffer> {
    let scene = frame.scene;
    let fit: SunCascade = cascade.cascade;
    // A map is sampled with the matrix it was drawn with, so a still one stays exact; only an item coming or going
    // within it changes it.
    let is_changed: bool = cascade.has_drawn_moving
      || cascade.drawn.is_none_or(|(version, contents)| {
        let frustum: CameraFrustum = fit.view.get_frustum();

        version != fit.version || scene.is_changed_since(contents, |sphere| frustum.reaches(sphere))
      });

    let interval: f32 = frame.settings.get_sway_interval(index);

    if !(is_changed
      || frame.settings.is_swaying(index)
        && frame
          .sway
          .is_redrawn_every(frame.sway.reach, fit.texel, cascade.drawn_at, interval))
    {
      cascade.turn.rest();

      return None;
    }

    Some(Self::offer(
      index,
      cascade,
      frame,
      scheduler,
      CascadeRequest {
        draw: CascadeDraw::Full,
        fit,
        is_now: Self::is_drawn_now(index, cascade, frame.settings.is_staggered, cascade.has_drawn_moving),
        held_for: None,
      },
    ))
  }

  /// Offers what a cascade keeping a static layer draws, as [`CascadeSplitState`] decides it.
  ///
  /// Its trees are drawn at its static layer's fit while the layer holds, else with a new one at the cascade's fit. Its
  /// map is composed at once when its opaque dynamic casters changed (`has_moving`), over the static layer it shows,
  /// unless a new one is drawn into it at once.
  fn offer_split(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    CascadeSplit {
      has_moving,
      is_dynamic_current,
    }: CascadeSplit,
    scheduler: &mut TimeSliceScheduler,
  ) -> SplitOffer {
    let scene = frame.scene;
    let current: SunCascade = cascade.cascade;
    let static_fit: SunCascade = cascade.static_fit;
    let is_changed: bool = cascade.drawn_static.is_some_and(|contents| {
      let frustum: CameraFrustum = static_fit.view.get_frustum();
      // Until a layer drawn ahead shows, the map shows the box of the one before it.
      let shown: Option<CameraFrustum> = cascade.is_swapped().then(|| cascade.drawn_fit.view.get_frustum());

      scene.is_changed_since(contents, |sphere| {
        frustum.reaches(sphere) || shown.as_ref().is_some_and(|shown| shown.reaches(sphere))
      })
    });
    // The nearest is always drawn at once, so asking ahead would only draw it more often.
    let is_ahead: bool = index > 0;
    // A map about to stop holding is asked for while its draw may still wait.
    let stray: Option<u32> = cascade.follow_stray();
    let held_for: Option<u32> = stray.filter(|_| is_ahead);
    let is_held: bool =
      cascade.drawn_static.is_some() && !is_changed && held_for.is_none() && current.is_held_by(&static_fit);

    if !is_ahead && is_held {
      Self::expect_redraw(index, stray, scheduler);
    }

    // Trees drawn only near the camera's view are drawn again before it turns or moves past them.
    let received_for: Option<u32> = cascade
      .received
      .as_mut()
      .and_then(|received| received.follow(frame.camera))
      .filter(|frames| is_ahead || *frames == 0);
    let interval: f32 = frame.settings.get_sway_interval(index);
    // The sweep under way, or one starting now, draws the slices its interval has reached, on its turns.
    let (started, first): (LevelTime, u32) = cascade
      .sway_sweep
      .unwrap_or_else(|| (frame.sway.get_sweep_start(cascade.drawn_at, interval), 0));
    let due: u32 = Self::get_sweep_due(
      index,
      scheduler.get_frame(),
      frame.settings.is_staggered,
      (first, frame.sway.get_swept(started, interval, SWEEP_SLICES)),
    );
    let state: CascadeSplitState = CascadeSplitState {
      has_moving,
      has_drawn_moving: cascade.has_drawn_moving,
      has_shown_static: cascade.shown_static.is_some(),
      is_dynamic_current,
      is_held,
      is_changed,
      is_stale: cascade.drawn.is_none() || !is_held || cascade.is_swapped() || received_for.is_some(),
      is_swayed: frame.settings.is_swaying(index)
        && frame
          .sway
          .is_redrawn_every(frame.sway.reach, current.texel, cascade.drawn_at, interval),
      sweep: cascade.sway_sweep.map(|(_, next)| next),
      due,
    };
    let is_dynamic_due: bool = state.is_dynamic_due();
    let compose = |scheduler: &mut TimeSliceScheduler| CompositionOffer {
      index,
      ticket: scheduler.offer(Self::get_composition_job(index)),
    };
    let Some((draw, is_urgent)) = state.choose() else {
      cascade.turn.rest();

      return SplitOffer {
        draw: None,
        composition: is_dynamic_due.then(|| compose(scheduler)),
      };
    };

    // A new sweep keeps the start its cadence gave it, which paces its slices.
    if matches!(draw, CascadeDraw::Banded(0, _)) && cascade.sway_sweep.is_none() {
      cascade.sway_sweep = Some((started, 0));
    }

    let is_now: bool = Self::is_drawn_now(
      index,
      cascade,
      frame.settings.is_staggered,
      is_urgent || received_for == Some(0),
    );
    // A new static layer drawn at once counts its copy as its own.
    let is_composed_apart: bool = is_dynamic_due && !(is_now && draw == CascadeDraw::Static);

    SplitOffer {
      draw: Some(Self::offer(
        index,
        cascade,
        frame,
        scheduler,
        CascadeRequest {
          draw,
          fit: draw.get_fit(current, static_fit),
          is_now,
          held_for: held_for.into_iter().chain(received_for).min(),
        },
      )),
      composition: is_composed_apart.then(|| compose(scheduler)),
    }
  }

  /// Announces a cascade's redraw for the next frame once its map holds for one more (`stray`).
  ///
  /// The nearest announces its own, so a farther map that ends with it is drawn before it instead of beside it.
  pub(crate) fn expect_redraw(index: usize, stray: Option<u32>, scheduler: &mut TimeSliceScheduler) {
    if stray == Some(1) {
      scheduler.expect_next(&Self::get_cascade_job(index, CascadeDraw::Static, true));
    }
  }

  /// Offers the draw a cascade asks for (`request`): at once, or within its stagger and before its map stops holding.
  fn offer(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    scheduler: &mut TimeSliceScheduler,
    CascadeRequest {
      draw,
      fit,
      is_now,
      held_for,
    }: CascadeRequest,
  ) -> CascadeOffer {
    cascade.turn.offer(
      scheduler,
      Self::get_cascade_job(index, draw, is_now).with_hard_deadline(held_for),
    );

    CascadeOffer {
      index,
      draw,
      fit,
      contents: frame.scene.get_contents(),
    }
  }

  /// Returns whether a cascade's draw is offered at once rather than within its stagger.
  ///
  /// It is for the nearest cascade, one never drawn or strayed past its map, an urgent draw, or with staggering off.
  pub(crate) fn is_drawn_now(index: usize, cascade: &ShadowCascadeView, is_staggered: bool, is_urgent: bool) -> bool {
    index == 0
      || is_urgent
      || cascade.drawn.is_none()
      || !is_staggered
      || !cascade.cascade.is_held_by(&cascade.drawn_fit)
  }

  /// Creates the job of a cascade's `draw`: at once when `is_now`, else within `2^index` frames.
  ///
  /// A run of a sweep's slices costs its share of a whole redraw of the trees. The one copy a layer drawn ahead takes to
  /// show, beside the trees, is left out.
  pub(crate) fn get_cascade_job(index: usize, draw: CascadeDraw, is_now: bool) -> TimeSliceJob {
    let (passes, seed, units): (&'static [&'static str], f32, f32) = match draw {
      CascadeDraw::Full => (&WHOLE_PASSES[index], WHOLE_SEEDS[index], 1.0),
      CascadeDraw::Static => (&STATIC_PASSES[index], WHOLE_SEEDS[index], 1.0),
      CascadeDraw::Swaying => (&FOLIAGE_PASSES[index], FOLIAGE_SEEDS[index], 1.0),
      CascadeDraw::Banded(first, last) => (
        &FOLIAGE_PASSES[index],
        FOLIAGE_SEEDS[index],
        last.saturating_sub(first) as f32 / SWEEP_SLICES as f32,
      ),
    };

    if is_now {
      TimeSliceJob::new_now(passes, seed, units)
    } else {
      TimeSliceJob::new_waiting(passes, seed, units, 1 << index)
    }
  }

  /// Creates the job of composing a cascade's map for its dynamic casters, whose own draws are jobs of their kinds.
  pub(crate) fn get_composition_job(index: usize) -> TimeSliceJob {
    TimeSliceJob::new_now(&COPY_PASSES[index], COPY_SEED, 1.0)
  }

  /// Returns the slice cascade `index`'s sweep draws up to on `frame`, from slice `first` towards those its interval
  /// reached (`swept`).
  ///
  /// Off its turn it returns `first`; turns follow `SWEEP_TURNS`, or come every frame with staggering off. A turn draws
  /// at most `SWEEP_MOST` slices for each frame between turns.
  pub(crate) fn get_sweep_due(index: usize, frame: u64, is_staggered: bool, (first, swept): (u32, u32)) -> u32 {
    let (every, from): (u64, u64) = SWEEP_TURNS
      .get(index)
      .copied()
      .filter(|_| is_staggered)
      .unwrap_or((1, 0));

    if frame % every != from {
      return first;
    }

    swept.min(first + SWEEP_MOST * every as u32)
  }

  /// Offers a band of a far cascade's next static layer and returns whether it did.
  ///
  /// It starts once the fit has strayed past `PREFETCH_HOLD` of what the static layer holds, at that fit, and restarts
  /// when the fit strays as far again or the scene changes under it. It offers nothing while the static layer holds
  /// well or must be redrawn whole, nor while the map still shows the layer it would draw into.
  pub(crate) fn offer_band(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    scheduler: &mut TimeSliceScheduler,
  ) -> bool {
    let scene = frame.scene;
    let current: SunCascade = cascade.cascade;
    let is_static_drawn: bool = cascade.drawn_static.is_some() && current.is_held_by(&cascade.static_fit);

    if !is_static_drawn || cascade.is_swapped() || current.is_held_within(&cascade.static_fit, PREFETCH_HOLD) {
      cascade.prefetch = None;

      return false;
    }

    let started: ShadowPrefetch = ShadowPrefetch {
      fit: current,
      contents: scene.get_contents(),
      bands: 0,
      turn: TimeSliceTurn::default(),
    };
    let prefetch: &mut ShadowPrefetch = cascade.prefetch.get_or_insert(started);
    let frustum: CameraFrustum = prefetch.fit.view.get_frustum();

    if !current.is_held_within(&prefetch.fit, PREFETCH_HOLD)
      || scene.is_changed_since(prefetch.contents, |sphere| frustum.reaches(sphere))
    {
      *prefetch = ShadowPrefetch {
        turn: prefetch.turn,
        ..started
      };
    }

    let job: TimeSliceJob = TimeSliceJob::new_waiting(
      &BAND_PASSES[index],
      WHOLE_SEEDS[index] / BANDS as f32,
      1.0,
      BAND_WAIT_MOST,
    );

    prefetch.turn.offer(scheduler, job);

    true
  }

  /// Returns how far inside the map drawn by `projection` a point lies, as a share of the map past the edge the sun's
  /// pass keeps off (`EDGE` in `common/sun_shadow.wgsl`); `None` outside it.
  fn get_cascade_inset(projection: Mat4, point: Vec3) -> Option<f32> {
    let clip: Vec4 = projection * point.extend(1.0);
    let (u, v): (f32, f32) = (clip.x * 0.5 + 0.5, clip.y * -0.5 + 0.5);
    let inset: f32 = u.min(v).min(1.0 - u).min(1.0 - v) - SUN_SHADOW_EDGE;

    (inset > 0.0 && clip.z > 0.0 && clip.z < 1.0).then_some(inset)
  }

  /// Returns each cascade's blend band: `blend`, raised to at least `NEAR_BLEND` for the nearest.
  pub(crate) fn get_cascade_blends(blend: f32) -> Vec4 {
    Vec4::from_array(std::array::from_fn(|index| {
      if index < NEAR_BLENDED {
        blend.max(NEAR_BLEND)
      } else {
        blend
      }
    }))
  }

  /// Samples points within `reach` metres of the `camera` that it sees, where the shadows of casters in reach can land.
  ///
  /// The points lie at shares of the reach along rays through a grid over the screen, its edges included, so a view of
  /// any width is covered.
  pub(crate) fn sample_seen(camera: &CameraView, reach: f32) -> Vec<Vec3> {
    let inverse: Mat4 = camera.get_view_projection().inverse();
    let last: f32 = (SEEN_GRID - 1) as f32;

    (0..SEEN_GRID * SEEN_GRID)
      .filter_map(|cell| {
        let x: f32 = (cell % SEEN_GRID) as f32 / last * 2.0 - 1.0;
        let y: f32 = (cell / SEEN_GRID) as f32 / last * 2.0 - 1.0;

        (inverse.project_point3(Vec3::new(x, y, 0.5)) - camera.position).try_normalize()
      })
      .flat_map(|ray| SEEN_SHARES.map(|share| camera.position + ray * reach * share))
      .collect()
  }

  /// Swaps in a cascade's static layer drawn ahead once every band of it is drawn; the map shows the old one until its
  /// next draw (`ShadowCascadeView::is_swapped`).
  fn swap_prefetched(index: usize, cascade: &mut ShadowCascadeView) {
    let Some(prefetch) = cascade.prefetch.filter(|prefetch| prefetch.bands == BANDS) else {
      return;
    };

    cascade.static_layer = Self::get_hidden_layer(index, cascade.static_layer);
    cascade.static_fit = prefetch.fit;
    cascade.drawn_static = Some(prefetch.contents);
    cascade.prefetch = None;
  }

  /// Returns the static layer far cascade `index` draws ahead into, the one of its two that is not `current`.
  pub(super) fn get_hidden_layer(index: usize, current: u32) -> u32 {
    let second: u32 = (RENDER_MAX_SHADOW_CASCADES + index - BANDED_FROM) as u32;

    if current == index as u32 { second } else { index as u32 }
  }

  /// Returns the region of a map `resolution` texels across that slices `first` to before `last` of `slices` cover:
  /// every column of their rows.
  pub(crate) fn get_slices_region((first, last): (u32, u32), slices: u32, resolution: u32) -> [u32; 4] {
    let (top, bottom): (u32, u32) = (first * resolution / slices, last * resolution / slices);

    [0, top, resolution, bottom.saturating_sub(top)]
  }
}
