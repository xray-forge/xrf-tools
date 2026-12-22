use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraFrustum, CameraView, RENDER_MAX_SHADOW_CASCADES};

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::cascade_split_state::CascadeSplitState;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::shadow_prefetch::ShadowPrefetch;
use crate::feature::lighting::shadows::level_shadows::{
  BAND_PASSES, BAND_WAIT_MOST, BANDED_FROM, BANDS, CascadeOffer, CascadeRequest, CascadeSplit, KEPT_PASSES, KEPT_SEED,
  LandedCasters, LevelShadows, NEAR_BLEND, NEAR_BLENDED, PREFETCH_HOLD, RECEIVED_MOVE_MOST, RECEIVED_TURN_MOST,
  SEEN_GRID, SEEN_SHARES, STATIC_PASSES, SUN_SHADOW_EDGE, SWAY_PASSES, SWAY_SEEDS, SWEEP_MOST, SWEEP_SLICES,
  SWEEP_TURNS, SeenPoint, WHOLE_PASSES, WHOLE_SEEDS,
};
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::lighting::sun::sun_view_rays::SunViewRays;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;
use crate::scene::static_scene::static_depth_range::StaticDepthRange;

impl LevelShadows {
  /// Fits the first `count` cascades and offers `scheduler` the draws they want this frame, with the dynamic casters
  /// landing in them and the bands of the far ones' next static layers.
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
    // How far along the light the level stands, which every cascade's casters and receivers stand within.
    let range: StaticDepthRange = scene.get_depth_range(frame.sun_direction.normalize_or_zero());

    while self.cascades.len() < count.min(RENDER_MAX_SHADOW_CASCADES) {
      let index: usize = self.cascades.len();

      self.cascades.push(ShadowCascadeView::new(device, view_layout, index));
    }

    let mut sampled: Vec<Vec<SeenPoint>> = self.sample_landing(frame.camera);

    for (index, cascade) in self.cascades.iter_mut().take(count).enumerate() {
      let width: f32 = frame.settings.get_cascade_width(index);

      cascade
        .cascade
        .fit(frame.camera, &mut rays, frame.sun_direction, width, resolution, range);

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
      // Its last draw of what lands in it still stands where nothing it drew changed within the box it drew at.
      let drawn: CameraFrustum = cascade.drawn_fit.view.get_frustum();
      let is_dynamic_current: bool = Self::is_dynamic_current(
        cascade.drawn_dynamic.as_ref(),
        self
          .dynamic
          .iter()
          .filter(|landed| landed.is_opaque_in(index))
          .map(|landed| landed.casters),
        |since| scene.is_movable_changed_since(since, |sphere| drawn.reaches(sphere)),
      );
      let offer: Option<CascadeOffer> = Self::offer_split(
        index,
        cascade,
        frame,
        CascadeSplit {
          has_moving,
          is_dynamic_current,
        },
        scheduler,
      );

      // The opaque dynamic casters are drawn with the cascade wherever they land and it draws, the translucent ones
      // every frame: offered for what they cost, a job a kind.
      for landed in self
        .dynamic
        .iter()
        .filter(|landed| landed.is_translucent_in(index) || offer.is_some() && landed.is_opaque_in(index))
      {
        scheduler.offer(TimeSliceJob::new_now(
          std::slice::from_ref(&landed.casters.passes[index]),
          landed.casters.seed,
          1.0,
        ));
      }

      self.offers.extend(offer);

      if index >= BANDED_FROM {
        cascade
          .band
          .get_or_insert_with(|| ViewBinding::new(device, view_layout));

        let is_static_offered: bool = self
          .offers
          .last()
          .is_some_and(|offer| offer.index == index && offer.draw == CascadeDraw::Static);

        if !is_static_offered && Self::offer_band(index, cascade, frame, scheduler) {
          self.band_offers.push(index);
        }
      }
    }
  }

  /// The points of each kind's reach the camera sees, as the sun's pass shades them (`sun_shadow`): the cascades tile
  /// the view, the far ones starting where the near ones end, so each shades a part of it. A kind landing by its
  /// bounds samples none.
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

  /// Marks which of the `dynamic` casters land in cascade `index`, fitted for this frame and blending into the next over
  /// `blend` of its map where there is one: a kind landing by its bounds wherever any of its casters can be drawn into
  /// the map; one landing by its reach where the cascade first shades a point of it (`sampled`), or blends into it from
  /// the one nearer, while its reach draws into the cascade at all.
  fn land_casters(
    dynamic: &mut [LandedCasters],
    sampled: &mut [Vec<SeenPoint>],
    frame: &ShadowFrame<'_>,
    cascade: &ShadowCascadeView,
    index: usize,
    blend: Option<f32>,
  ) {
    let projection: Mat4 = cascade.cascade.view.get_view_projection();
    // Every fit the cascade may draw at this frame: its own, its static layer's and its last draw's, where drawn.
    let current: CameraFrustum = cascade.cascade.view.get_frustum();
    let fits: [CameraFrustum; 3] = [
      current,
      cascade
        .drawn_static
        .map_or(current, |_| cascade.static_fit.view.get_frustum()),
      cascade.drawn.map_or(current, |_| cascade.drawn_fit.view.get_frustum()),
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

  /// Offers the draw a cascade drawn whole wants this frame, while the trees stand still: where its box moved, the
  /// scene changed under it or the sway shows.
  fn offer_whole(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    scheduler: &mut TimeSliceScheduler,
  ) -> Option<CascadeOffer> {
    let scene = frame.scene;
    let fit: SunCascade = cascade.cascade;
    // A map holds depth in the world, sampled with the matrix it was drawn with, so a still one is still exact; only an
    // item coming or going within what it covers changes it.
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
        is_urgent: cascade.has_drawn_moving,
        held_for: None,
        is_cached_while_waiting: false,
      },
    ))
  }

  /// Offers the draw a cascade keeping a static layer wants this frame, while the trees sway or anything moves, as
  /// [`CascadeSplitState::choose`] chooses it: over its static layer, at the fit that layer was drawn at, while the
  /// cascade's fit holds by it and nothing changed under it (the nearest cascade's only at the same snapped place, the
  /// sun alone turned); else a new static layer at the cascade's fit. One opaque dynamic casters land in (`has_moving`)
  /// draws them at once every frame they changed. Where its own draw waits, its kept layer's copy with them over it is
  /// offered too, drawn in its place.
  fn offer_split(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    CascadeSplit {
      has_moving,
      is_dynamic_current,
    }: CascadeSplit,
    scheduler: &mut TimeSliceScheduler,
  ) -> Option<CascadeOffer> {
    let scene = frame.scene;
    let current: SunCascade = cascade.cascade;
    let static_fit: SunCascade = cascade.static_fit;
    let is_changed: bool = cascade.drawn_static.is_some_and(|contents| {
      let frustum: CameraFrustum = static_fit.view.get_frustum();

      scene.is_changed_since(contents, |sphere| frustum.reaches(sphere))
    });
    // A map about to stop holding is drawn anew while its draw may still wait.
    let held_for: Option<u32> = cascade.follow_stray();
    let is_held: bool = cascade.drawn_static.is_some()
      && !is_changed
      && if index == 0 {
        current.is_held_in_place_by(&static_fit)
      } else {
        current.is_held_by(&static_fit) && held_for.is_none()
      };
    // Trees kept only where the camera saw their shadows are drawn again once it turned or moved far from where it was.
    let is_left: bool = cascade.received_at.is_some_and(|(eye, look)| {
      eye.distance(frame.camera.position) > RECEIVED_MOVE_MOST
        || look.dot(frame.camera.get_look()) < RECEIVED_TURN_MOST.to_radians().cos()
    });
    let interval: f32 = frame.settings.get_sway_interval(index);
    // The sweep under way, or one starting now, draws the slices its interval reached since it started, on its turns.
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
      is_kept: cascade.is_kept,
      is_dynamic_current,
      is_held,
      is_changed,
      is_stale: cascade.drawn.is_none() || !is_held || cascade.is_swapped() || is_left,
      is_swayed: frame.settings.is_swaying(index)
        && frame
          .sway
          .is_redrawn_every(frame.sway.reach, current.texel, cascade.drawn_at, interval),
      sweep: cascade.sway_sweep.map(|(_, next)| next),
      due,
    };
    let Some((draw, is_urgent)) = state.choose() else {
      cascade.turn.rest();

      return None;
    };

    // A sweep starting keeps the start its cadence gave it, which its slices are paced from once drawn.
    if matches!(draw, CascadeDraw::Banded(0, _)) && cascade.sway_sweep.is_none() {
      cascade.sway_sweep = Some((started, 0));
    }

    Some(Self::offer(
      index,
      cascade,
      frame,
      scheduler,
      CascadeRequest {
        draw,
        fit: draw.get_fit(current, static_fit, cascade.drawn_fit),
        is_urgent,
        held_for,
        is_cached_while_waiting: state.is_cached_while_waiting(),
      },
    ))
  }

  /// Offers the draw a cascade asks for (`request`): at once for the nearest, one never drawn, staggering off, one whose
  /// box strayed past its map, or an urgent one; else within its stagger and before its map stops holding, its kept
  /// layer's copy offered at once beside it where that is drawn in its place while it waits.
  fn offer(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    scheduler: &mut TimeSliceScheduler,
    CascadeRequest {
      draw,
      fit,
      is_urgent,
      held_for,
      is_cached_while_waiting,
    }: CascadeRequest,
  ) -> CascadeOffer {
    let is_now: bool = Self::is_drawn_now(index, cascade, frame.settings.is_staggered, is_urgent);

    cascade.turn.offer(
      scheduler,
      Self::get_cascade_job(index, draw, is_now).with_hard_deadline(held_for),
    );

    CascadeOffer {
      index,
      draw,
      fit,
      contents: frame.scene.get_contents(),
      cached: (!is_now && is_cached_while_waiting)
        .then(|| scheduler.offer(Self::get_cascade_job(index, CascadeDraw::Cached, true))),
    }
  }

  /// Whether a cascade's draw is offered at once rather than within its stagger: the nearest, seen closest; and one
  /// never drawn (or forgotten, as by a cut) or strayed past its map, which shows wrong until drawn; and any while
  /// staggering is off or its draw is urgent.
  pub(crate) fn is_drawn_now(index: usize, cascade: &ShadowCascadeView, is_staggered: bool, is_urgent: bool) -> bool {
    index == 0
      || is_urgent
      || cascade.drawn.is_none()
      || !is_staggered
      || !cascade.cascade.is_held_by(&cascade.drawn_fit)
  }

  /// The job a cascade's `draw` is offered as: at once where `is_now`, else within its stagger of `2^index` frames; a
  /// run of a sweep's slices as its share of a whole redraw of the trees.
  pub(crate) fn get_cascade_job(index: usize, draw: CascadeDraw, is_now: bool) -> TimeSliceJob {
    let (passes, seed, units): (&'static [&'static str], f32, f32) = match draw {
      CascadeDraw::Full => (&WHOLE_PASSES[index], WHOLE_SEEDS[index], 1.0),
      CascadeDraw::Static => (&STATIC_PASSES[index], WHOLE_SEEDS[index], 1.0),
      CascadeDraw::Swaying => (&SWAY_PASSES[index], SWAY_SEEDS[index], 1.0),
      CascadeDraw::Cached => (&KEPT_PASSES[index], KEPT_SEED, 1.0),
      CascadeDraw::Banded(first, last) => (
        &SWAY_PASSES[index],
        SWAY_SEEDS[index],
        last.saturating_sub(first) as f32 / SWEEP_SLICES as f32,
      ),
    };

    if is_now {
      TimeSliceJob::new_now(passes, seed, units)
    } else {
      TimeSliceJob::new_waiting(passes, seed, units, 1 << index)
    }
  }

  /// The slice cascade `index`'s sweep from slice `first` draws up to on `frame`, of those its interval reached
  /// (`swept`): none past `first` off its turn (`SWEEP_TURNS`, every frame while staggering is off), at most
  /// `SWEEP_MOST` for each frame its turns are apart.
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

  /// Offers a band of a far cascade's next static layer, drawn ahead once its fit strayed past `PREFETCH_HOLD` of what
  /// its static layer holds, at the fit it strayed to; started again where the fit strays as far from that or the scene
  /// changes under it. Answers whether it did: not while its static layer holds well or is drawn again whole this
  /// frame.
  fn offer_band(
    index: usize,
    cascade: &mut ShadowCascadeView,
    frame: &ShadowFrame<'_>,
    scheduler: &mut TimeSliceScheduler,
  ) -> bool {
    let scene = frame.scene;
    let current: SunCascade = cascade.cascade;
    let is_static_drawn: bool = cascade.drawn_static.is_some() && current.is_held_by(&cascade.static_fit);

    if !is_static_drawn || current.is_held_within(&cascade.static_fit, PREFETCH_HOLD) {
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

  /// How far in from its map's edge a cascade drawn by `projection` holds a point, past the edge the sun's pass keeps
  /// off (`EDGE` in `common/sun_shadow.wgsl`), as a share of the map; none where it does not hold it.
  fn get_cascade_inset(projection: Mat4, point: Vec3) -> Option<f32> {
    let clip: Vec4 = projection * point.extend(1.0);
    let (u, v): (f32, f32) = (clip.x * 0.5 + 0.5, clip.y * -0.5 + 0.5);
    let inset: f32 = u.min(v).min(1.0 - u).min(1.0 - v) - SUN_SHADOW_EDGE;

    (inset > 0.0 && clip.z > 0.0 && clip.z < 1.0).then_some(inset)
  }

  /// Each cascade's blend band, the settings' `blend` widened to `NEAR_BLEND` for the nearest.
  pub(crate) fn get_cascade_blends(blend: f32) -> Vec4 {
    Vec4::from_array(std::array::from_fn(|index| {
      if index < NEAR_BLENDED {
        blend.max(NEAR_BLEND)
      } else {
        blend
      }
    }))
  }

  /// Points of the sphere `reach` metres about the `camera` that it sees, where the shadows of what stands within it
  /// land: along rays through a grid over the screen, its edges included, at shares of the reach, so a view of any
  /// width samples it. What the camera does not see casts onto nothing it shows, and no cascade's box reaches behind it.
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

  /// Takes a cascade's static layer drawn ahead in place of its current, once every band of it is drawn; its map shows
  /// the last until its next draw (`ShadowCascadeView::is_swapped`).
  fn swap_prefetched(index: usize, cascade: &mut ShadowCascadeView) {
    let Some(prefetch) = cascade.prefetch.filter(|prefetch| prefetch.bands == BANDS) else {
      return;
    };

    cascade.static_layer = Self::get_hidden_layer(index, cascade.static_layer);
    cascade.static_fit = prefetch.fit;
    cascade.drawn_static = Some(prefetch.contents);
    cascade.prefetch = None;
  }

  /// The static layer far cascade `index` draws ahead into, the one of its two that is not its `current`.
  pub(super) fn get_hidden_layer(index: usize, current: u32) -> u32 {
    let second: u32 = (RENDER_MAX_SHADOW_CASCADES + index - BANDED_FROM) as u32;

    if current == index as u32 { second } else { index as u32 }
  }

  /// The region of a map `resolution` texels across that slices `first` to before `last` of `slices` cover: every
  /// column of their rows, all the slices together covering every row.
  pub(crate) fn get_slices_region((first, last): (u32, u32), slices: u32, resolution: u32) -> [u32; 4] {
    let (top, bottom): (u32, u32) = (first * resolution / slices, last * resolution / slices);

    [0, top, resolution, bottom.saturating_sub(top)]
  }
}
