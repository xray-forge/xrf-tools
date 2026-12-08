use xrf_math::glam::{Vec3, Vec4};

use crate::camera::camera_view::CameraView;
use crate::contract::feature::lighting::render_shadow_settings::RENDER_MAX_SHADOW_CASCADES;
use crate::contract::viewport::render_rect::RenderRect;
use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::{
  BANDS, LandedCasters, LevelShadows, STATIC_LAYERS, SWEEP_SLICES,
};
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::shadow::shadow_frame::ShadowFrame;

impl LevelShadows {
  /// Fits the cascades, offers those wanting a draw to `scheduler` while the sun lights anything, and takes what the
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

    // A cascade past those asked for holds nothing, drawn afresh once it is asked for again.
    for (index, cascade) in self.cascades.iter_mut().enumerate().skip(count) {
      cascade.release(index);
    }

    self.offers.clear();
    self.band_offers.clear();
    self.due.clear();
    self.bands.clear();

    self.dynamic.clear();
    self.dynamic.extend(frame.casters.iter().map(|&casters| LandedCasters {
      casters,
      cascades: [false; RENDER_MAX_SHADOW_CASCADES],
    }));
    self.values.blends = Self::get_cascade_blends(settings.blend);

    // The static layers pay only while the trees sway or any dynamic casters cast: still, a cascade draws again only
    // where its static layer would.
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

    let kept_count: usize = frame
      .casters
      .iter()
      .map(|casters| Self::get_reached_count(settings, casters.reach))
      .max()
      .unwrap_or(0);

    match (&self.maps, self.statics.is_some() && kept_count > 0) {
      (Some(maps), true) if self.kept.as_ref().is_none_or(|kept| kept.layers.len() != kept_count) => {
        self.kept = Some(SunShadowMaps::new_kept(device, maps.resolution, kept_count as u32));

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

    // A sun of no colour lights nothing its shadow could take away: no cascade is drawn, the maps keeping their last.
    if count > 0 && frame.is_sunlit {
      self.offer_cascades(device, view_layout, frame, count, scheduler);
    }

    let look: Vec3 = -frame.camera.view.inverse().z_axis.truncate();

    self.values.forward = look.extend(0.0);
    self.values.filter_reach = settings.get_filter();
    self.values.resolution = self.maps.as_ref().map_or(1, |maps| maps.resolution) as f32;
    self.values.bias = settings.bias;
  }

  /// Readies the cascades and bands `scheduler` granted to be culled and drawn, marking each drawn; one not granted
  /// waits a frame more. `encoder` takes what readying them writes.
  pub(crate) fn commit_cascades(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    scheduler: &TimeSliceScheduler,
  ) {
    let scene = frame.scene;
    let resolution: u32 = self.maps.as_ref().map_or(1, |maps| maps.resolution);
    // Taken out while the cascades are readied, which reads the rest of the shadow.
    let mut culls: ShadowCulls = self
      .culls
      .take()
      .unwrap_or_else(|| ShadowCulls::new(device, ["sun shadow lists", "sun shadow draw arguments"]));
    // A cut readied to be culled and drawn by `view`, culled with the frame's others: answers its slot.
    let ready =
      |culls: &mut ShadowCulls, binding: &ViewBinding, encoder: &mut FrameEncoder, view: &CameraView, rect| {
        let camera: CameraUniform = CameraUniform::new(view, rect, Vec4::ZERO);

        binding.write(encoder, &camera);

        culls.add(encoder, &scene.cull, &camera.planes, ShadowCull::Cascade)
      };

    culls.begin(scene.cull.get_list_bytes());
    let whole: RenderRect = RenderRect {
      x: 0,
      y: 0,
      width: resolution,
      height: resolution,
    };

    for offer in std::mem::take(&mut self.offers) {
      let has_moving: bool = self.has_moving(offer.index);
      let has_kept: bool = self.kept.is_some();
      let landed: Vec<DrawableKind> = self.list_landed(offer.index).map(|casters| casters.kind).collect();
      let cascade: &mut ShadowCascadeView = &mut self.cascades[offer.index];

      // A draw that waits its turn has its kept layer's copy drawn in its place, where that was offered, at the fit the
      // kept layer was drawn at.
      let (draw, fit): (CascadeDraw, SunCascade) = if scheduler.is_granted(offer.ticket) {
        cascade.waited = 0;

        (offer.draw, offer.fit)
      } else {
        cascade.waited += 1;

        match offer.cached.filter(|ticket| scheduler.is_granted(*ticket)) {
          Some(_) => (CascadeDraw::Cached, cascade.drawn_fit),
          None => continue,
        }
      };

      let slot: Option<u32> = match draw {
        // A kept layer's copy culls nothing, so it takes no slot; its view stays the fit's.
        CascadeDraw::Cached => {
          cascade
            .view
            .write(encoder, &CameraUniform::new(&fit.view, whole, Vec4::ZERO));

          None
        }
        // A band's view sees its rows alone, so the dynamic casters drawn over the whole map take a view of their own.
        CascadeDraw::Banded(first, last) => {
          let [x, y, width, height] = Self::get_slices_region((first, last), SWEEP_SLICES, resolution);
          let slot: u32 = ready(
            &mut culls,
            &cascade.view,
            encoder,
            &fit.get_rows_view((y, y + height), resolution),
            RenderRect {
              x: x.cast_signed(),
              y: y.cast_signed(),
              width,
              height,
            },
          );

          if has_moving {
            cascade
              .dynamic_view
              .write(encoder, &CameraUniform::new(&fit.view, whole, Vec4::ZERO));
          }

          Some(slot)
        }
        _ => Some(ready(&mut culls, &cascade.view, encoder, &fit.view, whole)),
      };

      self.due.push((offer.index, draw, slot));
      cascade.note_drawn(draw, fit, offer.contents, frame.sway.time, (has_moving, has_kept));
      cascade.drawn_dynamic = cascade.has_drawn_moving.then(|| (scene.get_movable_contents(), landed));

      // Swaying or kept trees are drawn only where their shadows can fall in view, so they follow the camera.
      if matches!(draw, CascadeDraw::Static | CascadeDraw::Swaying) {
        cascade.received_at = (cascade.is_kept || frame.settings.is_swaying(offer.index))
          .then(|| (frame.camera.position, frame.camera.get_look()));
      } else if draw == CascadeDraw::Full {
        cascade.received_at = None;
      }

      if let Some(slot) = slot {
        culls.set_received(slot, cascade.received_at.is_some());
      }

      self.values.matrices[offer.index] = fit.view.get_view_projection();
      self.values.texels[offer.index] = fit.texel;
    }

    for (index, ticket) in std::mem::take(&mut self.band_offers) {
      let cascade: &mut ShadowCascadeView = &mut self.cascades[index];
      let (Some(prefetch), Some(band)) = (cascade.prefetch.as_mut(), cascade.band.as_ref()) else {
        continue;
      };

      if !scheduler.is_granted(ticket) {
        prefetch.waited += 1;

        continue;
      }

      let [x, y, width, height] = Self::get_slices_region((prefetch.bands, prefetch.bands + 1), BANDS, resolution);
      let slot: u32 = ready(
        &mut culls,
        band,
        encoder,
        &prefetch.fit.get_rows_view((y, y + height), resolution),
        RenderRect {
          x: x.cast_signed(),
          y: y.cast_signed(),
          width,
          height,
        },
      );

      self.bands.push((
        index,
        prefetch.bands,
        Self::get_hidden_layer(index, cascade.static_layer),
        slot,
      ));
      prefetch.bands += 1;
      prefetch.waited = 0;
    }

    culls.reserve(device);
    self.culls = Some(culls);
  }
}
