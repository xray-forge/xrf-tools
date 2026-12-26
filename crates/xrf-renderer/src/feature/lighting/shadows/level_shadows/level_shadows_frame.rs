use xrf_math::glam::{UVec4, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RENDER_MAX_SHADOW_CASCADES, RenderRect};

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::received_views::ReceivedViews;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::{
  BANDS, BandDue, CascadeDue, CascadeOffer, LandedCasters, LevelShadows, STATIC_LAYERS, SWEEP_SLICES,
};
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::shadow_caster_opacity::ShadowCasterOpacity;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;

impl LevelShadows {
  /// Fits the cascades, offers their draws to `scheduler` while the sun lights anything, and updates the uniform the
  /// sun samples them by.
  pub(crate) fn prepare_cascades(
    &mut self,
    device: &wgpu::Device,
    view_layout: &wgpu::BindGroupLayout,
    frame: &ShadowFrame<'_>,
    scheduler: &mut TimeSliceScheduler,
  ) {
    let settings = frame.settings;
    let count: usize = settings.get_cascade_count();

    self.values.count = count as u32;
    self.cadence.follow(frame.sway.time, settings.is_staggered);

    // A cascade past those asked for is released, and drawn afresh when asked for again.
    for (index, cascade) in self.cascades.iter_mut().enumerate().skip(count) {
      cascade.release(index);
    }

    self.offers.clear();
    self.band_offers.clear();
    self.due.clear();
    self.bands.clear();
    self.translucents.clear();

    self.dynamic.clear();
    self.dynamic.extend(frame.casters.iter().map(|&casters| LandedCasters {
      casters,
      cascades: [false; RENDER_MAX_SHADOW_CASCADES],
    }));
    self.values.blends = Self::get_cascade_blends(settings.blend);
    self.values.translucent_strength = Self::get_translucent_strength(frame.casters);
    self.values.foliage_strength = frame.foliage_strength;

    self.fit_layers(device, frame, count);

    // A sun without colour has no light to shadow, so no cascade is drawn and the maps keep their last contents.
    if count > 0 && frame.is_sunlit {
      self.offer_cascades(device, view_layout, frame, count, scheduler);
    }

    let look: Vec3 = -frame.camera.view.inverse().z_axis.truncate();

    self.values.forward = look.extend(0.0);
    self.values.filter_reach = settings.get_filter();
    self.values.resolution = self.maps.as_ref().map_or(1, |maps| maps.resolution) as f32;
    self.values.bias = settings.bias;
  }

  /// Returns the largest share of the sun any translucent one of `casters` takes, since they share a layer.
  pub(crate) fn get_translucent_strength(casters: &[DynamicCasters]) -> f32 {
    casters
      .iter()
      .filter_map(|casters| match casters.opacity {
        ShadowCasterOpacity::Opaque => None,
        ShadowCasterOpacity::Translucent { strength } => Some(strength),
      })
      .fold(0.0, f32::max)
  }

  /// Returns how many of the nearest cascades the frame's opaque (`is_opaque`) or translucent dynamic casters reach.
  fn get_layer_count(frame: &ShadowFrame<'_>, is_opaque: bool) -> u32 {
    frame
      .casters
      .iter()
      .filter(|casters| casters.opacity.is_opaque() == is_opaque)
      .map(|casters| Self::get_reached_count(frame.settings, casters.reach) as u32)
      .max()
      .unwrap_or(0)
  }

  /// Creates the static and kept layers the first `count` cascades need this frame, and releases those not needed.
  ///
  /// Translucent layers stay until the maps are made anew, so casters coming and going never redraw every cascade.
  fn fit_layers(&mut self, device: &wgpu::Device, frame: &ShadowFrame<'_>, count: usize) {
    let translucents: u32 = Self::get_layer_count(frame, false);

    if let Some(resolution) = self
      .maps
      .as_ref()
      .filter(|maps| maps.get_translucent_count() < translucents)
      .map(|maps| maps.resolution)
    {
      self.make_maps(device, resolution, translucents);
    }

    // Static layers pay only while the trees sway or dynamic casters cast; otherwise a cascade redraws exactly when its
    // static layer would.
    let is_moving: bool = frame.sway.amplitude * frame.sway.reach > 0.0 || !frame.casters.is_empty();

    match (&self.maps, is_moving && count > 0) {
      (Some(maps), true) if self.statics.is_none() => {
        self.statics = Some(SunShadowMaps::new_static(device, maps.resolution, STATIC_LAYERS));
      }
      (_, false) if self.statics.is_some() => {
        self.statics = None;

        for (index, cascade) in self.cascades.iter_mut().enumerate() {
          cascade.forget_static(index);
        }
      }
      _ => {}
    }

    let kept_count: u32 = Self::get_layer_count(frame, true);

    match (&self.maps, self.statics.is_some() && kept_count > 0) {
      (Some(maps), true)
        if self
          .kept
          .as_ref()
          .is_none_or(|kept| kept.layers.len() as u32 != kept_count) =>
      {
        self.kept = Some(SunShadowMaps::new_kept(device, maps.resolution, kept_count));

        for cascade in &mut self.cascades {
          cascade.is_kept = false;
        }
      }
      (_, false) if self.kept.is_some() => {
        self.kept = None;

        for cascade in &mut self.cascades {
          cascade.is_kept = false;
        }
      }
      _ => {}
    }
  }

  /// Readies the cascades and bands `scheduler` granted, each as a view of the shadow `culls`, and marks them drawn.
  ///
  /// One not granted waits another frame, and one without a slot left is owed the next.
  pub(crate) fn commit_cascades(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    for offer in std::mem::take(&mut self.offers) {
      self.commit_cascade(encoder, frame, (scheduler, &mut *culls), &offer);
    }

    for index in std::mem::take(&mut self.band_offers) {
      self.commit_band(encoder, frame, (scheduler, &mut *culls), index);
    }

    self.commit_translucents(encoder, frame.sway.time);
  }

  /// Readies the translucent layer of every cascade translucent casters land in and whose cadence is due at `time`.
  ///
  /// It is drawn at the fit the cascade's map holds, since both are sampled together, so a map drawn at a new fit makes
  /// it due.
  fn commit_translucents(&mut self, encoder: &mut FrameEncoder, time: LevelTime) {
    let resolution: u32 = self.maps.as_ref().map_or(1, |maps| maps.resolution);

    self.values.translucent_layers = UVec4::splat(ShadowUniform::NO_LAYER);

    for (index, cascade) in self.cascades.iter_mut().enumerate() {
      if cascade.drawn.is_none() || !self.dynamic.iter().any(|landed| landed.is_translucent_in(index)) {
        cascade.drawn_translucent = None;

        continue;
      }

      self.values.translucent_layers[index] = SunShadowMaps::TRANSLUCENT_FROM + index as u32;

      if !self.cadence.is_due(index, cascade.drawn_translucent) {
        continue;
      }

      cascade.drawn_translucent = Some(time);
      cascade.dynamic_view.write(
        encoder,
        &Self::create_camera(&cascade.drawn_fit.view, [0, 0, resolution, resolution]),
      );
      self.translucents.push(index);
    }
  }

  /// Readies an offered cascade's draw, or its kept layer's copy when the draw waits and the copy was offered.
  fn commit_cascade(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
    offer: &CascadeOffer,
  ) {
    let resolution: u32 = self.maps.as_ref().map_or(1, |maps| maps.resolution);
    let whole: [u32; 4] = [0, 0, resolution, resolution];
    let has_moving: bool = self.has_moving(offer.index);
    let has_kept: bool = self.kept.is_some();
    let landed: Vec<DrawableKind> = self.list_landed(offer.index).map(|casters| casters.kind).collect();
    let cascade: &mut ShadowCascadeView = &mut self.cascades[offer.index];

    let (draw, fit): (CascadeDraw, SunCascade) = if cascade.turn.take(scheduler) > 0 {
      (offer.draw, offer.fit)
    } else {
      match offer.cached.filter(|ticket| scheduler.is_granted(*ticket)) {
        Some(_) => (CascadeDraw::Cached, cascade.drawn_fit),
        None => return,
      }
    };

    let slot: Option<u32> = match draw {
      // A kept layer's copy culls nothing, so it takes no slot.
      CascadeDraw::Cached => {
        cascade.view.write(encoder, &Self::create_camera(&fit.view, whole));

        None
      }
      // A band's view covers its rows alone, so the dynamic casters over the whole map need a view of their own.
      CascadeDraw::Banded(first, last) => {
        let rows: [u32; 4] = Self::get_slices_region((first, last), SWEEP_SLICES, resolution);
        let Some(slot) = Self::ready_rows(encoder, frame, &mut *culls, &cascade.view, &fit, rows, resolution) else {
          cascade.turn.defer();

          return;
        };

        if has_moving {
          cascade
            .dynamic_view
            .write(encoder, &Self::create_camera(&fit.view, whole));
        }

        Some(slot)
      }
      CascadeDraw::Full | CascadeDraw::Static | CascadeDraw::Swaying => {
        let Some(slot) = Self::ready(
          encoder,
          frame,
          &mut *culls,
          &cascade.view,
          &Self::create_camera(&fit.view, whole),
        ) else {
          cascade.turn.defer();

          return;
        };

        Some(slot)
      }
    };

    self.due.push(CascadeDue {
      index: offer.index,
      draw,
      slot,
    });
    cascade.note_drawn(draw, fit, offer.contents, frame.sway.time, (has_moving, has_kept));
    cascade.drawn_dynamic = cascade
      .has_drawn_moving
      .then(|| (frame.scene.get_movable_contents(), landed));

    // Swaying or kept trees are drawn only where their shadows can fall in view, so they depend on the camera.
    match draw {
      CascadeDraw::Static | CascadeDraw::Swaying => {
        cascade.received =
          (cascade.is_kept || frame.settings.is_swaying(offer.index)).then(|| ReceivedViews::new(frame.camera));
      }
      CascadeDraw::Banded(first, last) => {
        if let Some(received) = &mut cascade.received {
          received.note_swept(frame.camera, (first, last));
        }
      }
      CascadeDraw::Full => cascade.received = None,
      CascadeDraw::Cached => {}
    }

    if let Some(slot) = slot {
      culls.set_received(slot, cascade.received.is_some());
    }

    self.values.matrices[offer.index] = fit.view.get_view_projection();
    self.values.texels[offer.index] = fit.texel;
  }

  /// Readies the next undrawn band of a far cascade's next static layer.
  fn commit_band(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
    index: usize,
  ) {
    let resolution: u32 = self.maps.as_ref().map_or(1, |maps| maps.resolution);
    let cascade: &mut ShadowCascadeView = &mut self.cascades[index];
    let (Some(prefetch), Some(view)) = (cascade.prefetch.as_mut(), cascade.band.as_ref()) else {
      return;
    };

    if prefetch.turn.take(scheduler) == 0 {
      return;
    }

    let band: u32 = prefetch.bands;
    let rows: [u32; 4] = Self::get_slices_region((band, band + 1), BANDS, resolution);
    let Some(slot) = Self::ready_rows(encoder, frame, culls, view, &prefetch.fit, rows, resolution) else {
      prefetch.turn.defer();

      return;
    };

    let layer: u32 = Self::get_hidden_layer(index, cascade.static_layer);

    self.bands.push(BandDue {
      index,
      band,
      layer,
      slot,
    });
    prefetch.bands += 1;
  }

  /// Readies the cut of a map's `rows` as `ready` does, for a map `resolution` texels across drawn at `fit`.
  fn ready_rows(
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    culls: &mut ShadowCulls,
    view: &ViewBinding,
    fit: &SunCascade,
    rows: [u32; 4],
    resolution: u32,
  ) -> Option<u32> {
    let [_, top, _, height] = rows;
    let camera: CameraUniform = Self::create_camera(&fit.get_rows_view((top, top + height), resolution), rows);

    Self::ready(encoder, frame, culls, view, &camera)
  }

  /// Adds a cut to `culls`, writes its `camera` into `view`, and returns its slot, or `None` when none is left.
  fn ready(
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    culls: &mut ShadowCulls,
    view: &ViewBinding,
    camera: &CameraUniform,
  ) -> Option<u32> {
    let slot: u32 = culls.add(encoder, &frame.scene.cull, &camera.planes, ShadowCull::Cascade)?;

    view.write(encoder, camera);

    Some(slot)
  }

  /// Creates the camera uniform for a `region` of a map seen by `view`.
  fn create_camera(view: &CameraView, [x, y, width, height]: [u32; 4]) -> CameraUniform {
    let viewport: RenderRect = RenderRect {
      x: x.cast_signed(),
      y: y.cast_signed(),
      width,
      height,
    };

    CameraUniform::new(view, viewport, Vec4::ZERO)
  }
}
