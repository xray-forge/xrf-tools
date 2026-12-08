use xrf_math::glam::{Vec3, Vec4};

use crate::camera::camera_view::CameraView;
use crate::contract::feature::lighting::render_shadow_settings::RENDER_MAX_SHADOW_CASCADES;
use crate::contract::viewport::render_rect::RenderRect;
use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::shadow_map_array::ShadowMapArray;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::{LandedCasters, LevelShadows, STATIC_LAYERS};
use crate::feature::lighting::shadows::shadow_view::ShadowView;
use crate::feature::scene::drawable::casters::shadow_update_mode::ShadowUpdateMode;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::pass::view::camera_uniform::CameraUniform;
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
    self.frame_due.clear();
    self.values.frame_layers = Vec4::ZERO;

    self.dynamic.clear();
    self.dynamic.extend(frame.casters.iter().map(|&casters| LandedCasters {
      casters,
      cascades: [false; RENDER_MAX_SHADOW_CASCADES],
    }));
    self.values.blends = Self::get_cascade_blends(settings.blend);

    // The static layers pay only while the trees sway or any dynamic casters drawn over the maps cast: still, a cascade
    // draws again only where its static layer would.
    let composed: Vec<usize> = frame
      .casters
      .iter()
      .map(|casters| Self::get_reached_count(settings, casters.reach))
      .zip(frame.casters)
      .filter(|(reached, casters)| (0..*reached).any(|index| casters.update.is_composed_at(self.get_resolution(index))))
      .map(|(reached, _)| reached)
      .collect();
    let is_moving: bool = frame.sway.amplitude * frame.sway.reach > 0.0 || !composed.is_empty();

    match (&self.maps, is_moving && count > 0) {
      (Some(_), true) if self.statics.is_none() => {
        self.statics = Some(SunShadowMaps::new_static(device, settings, STATIC_LAYERS));
      }
      (_, false) if self.statics.is_some() => {
        self.statics = None;

        for (index, cascade) in self.cascades.iter_mut().enumerate() {
          cascade.forget_static(index);
        }
      }
      _ => {}
    }

    let kept_count: usize = composed.into_iter().max().unwrap_or(0);

    match (&self.maps, self.statics.is_some() && kept_count > 0) {
      (Some(_), true)
        if self
          .kept
          .as_ref()
          .is_none_or(|kept| kept.get_layer_count() != kept_count) =>
      {
        self.kept = Some(SunShadowMaps::new_kept(device, settings, kept_count as u32));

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

    self.prepare_frame_maps(device, frame, count);

    // A sun of no colour lights nothing its shadow could take away: no cascade is drawn, the maps keeping their last.
    if count > 0 && frame.is_sunlit {
      self.offer_cascades(device, view_layout, frame, count, scheduler);
    }

    let look: Vec3 = -frame.camera.view.inverse().z_axis.truncate();

    self.values.forward = look.extend(0.0);
    self.values.filter_reach = settings.get_filter();
    self.values.resolutions = Vec4::from_array(std::array::from_fn(|index| self.get_resolution(index) as f32));
    self.values.bias = settings.bias;
    self.values.frame_resolution = self.frame_maps.as_ref().map_or(1, |maps| maps.resolution) as f32;
  }

  /// Makes the frame layers the dynamic casters drawn every frame at a size other than a cascade's they reach ask for: a
  /// layer for each of the `count` cascades the farthest of them reaches, at the largest size any asks for; again where
  /// either changed, and let go while none cast.
  fn prepare_frame_maps(&mut self, device: &wgpu::Device, frame: &ShadowFrame<'_>, count: usize) {
    let (layers, resolution): (usize, u32) = frame
      .casters
      .iter()
      .filter_map(|casters| {
        let reached: usize = Self::get_reached_count(frame.settings, casters.reach).min(count);
        let is_layered: bool = (0..reached).any(|index| !casters.update.is_composed_at(self.get_resolution(index)));

        match casters.update {
          ShadowUpdateMode::EveryFrame { resolution } if is_layered => Some((reached, resolution)),
          _ => None,
        }
      })
      .fold((0, 0), |(layers, most), (reached, resolution)| {
        (layers.max(reached), most.max(resolution))
      });

    if self.maps.is_none() || layers == 0 {
      self.frame_maps = None;

      return;
    }

    if self
      .frame_maps
      .as_ref()
      .is_none_or(|maps| maps.layers.len() != layers || !maps.is_sized(device, resolution))
    {
      self.frame_maps = Some(ShadowMapArray::new(
        device,
        resolution,
        layers as u32,
        "sun frame shadow maps",
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
      ));
    }
  }

  /// Readies the frame layer of each cascade the dynamic casters drawn every frame land in, once its map is drawn: its
  /// view at the fit the map was drawn at, so the layer's texels lie over the map's.
  fn commit_frame_layers(&mut self, encoder: &mut FrameEncoder, frame: &ShadowFrame<'_>) {
    let Some(resolution) = self.frame_maps.as_ref().map(|maps| maps.resolution) else {
      return;
    };
    let layers: usize = self.frame_maps.as_ref().map_or(0, |maps| maps.layers.len());
    let whole: RenderRect = RenderRect {
      x: 0,
      y: 0,
      width: resolution,
      height: resolution,
    };

    for (index, cascade) in self.cascades.iter().enumerate().take(layers) {
      let map_resolution: u32 = self.get_resolution(index);
      let is_layered: bool = self
        .dynamic
        .iter()
        .any(|landed| landed.is_layered_into(index, map_resolution));

      if !frame.is_sunlit || !is_layered || cascade.drawn.is_none() {
        continue;
      }

      cascade
        .frame_view
        .write(encoder, &CameraUniform::new(&cascade.drawn_fit.view, whole, Vec4::ZERO));
      self.frame_due.push(index);
      self.values.frame_layers[index] = 1.0;
    }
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
    let list_bytes: u64 = scene.cull.get_list_bytes();
    let ready = |cut: &mut ShadowView, encoder: &mut FrameEncoder, view: &CameraView, rect| {
      cut.reserve_lists(device, list_bytes);
      scene.cull.reset_args(encoder, &cut.args);
      cut.view.write(encoder, &CameraUniform::new(view, rect, Vec4::ZERO));
    };
    let get_whole = |resolution: u32| RenderRect {
      x: 0,
      y: 0,
      width: resolution,
      height: resolution,
    };

    for offer in std::mem::take(&mut self.offers) {
      let resolution: u32 = self.get_resolution(offer.index);
      let whole: RenderRect = get_whole(resolution);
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

      match draw {
        // A kept layer's copy culls nothing, so its cut takes no lists or arguments; its view stays the fit's.
        CascadeDraw::Cached => cascade
          .cut
          .view
          .write(encoder, &CameraUniform::new(&fit.view, whole, Vec4::ZERO)),
        // A band's cut sees its rows alone, so the dynamic casters drawn over the whole map take a view of their own.
        CascadeDraw::Banded(band) => {
          let [x, y, width, height] = Self::get_band_region(band, resolution);

          ready(
            &mut cascade.cut,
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
        }
        _ => ready(&mut cascade.cut, encoder, &fit.view, whole),
      }

      self.due.push((offer.index, draw));
      cascade.note_drawn(draw, fit, offer.contents, frame.sway.time, (has_moving, has_kept));
      cascade.drawn_dynamic = cascade.has_drawn_moving.then(|| (scene.get_movable_contents(), landed));

      // Swaying or kept trees are drawn only where their shadows can fall in view, so they follow the camera.
      if matches!(draw, CascadeDraw::Static | CascadeDraw::Swaying) {
        cascade.received_at = (cascade.is_kept || frame.settings.is_swaying(offer.index))
          .then(|| (frame.camera.position, frame.camera.get_look()));
      } else if draw == CascadeDraw::Full {
        cascade.received_at = None;
      }

      self.values.matrices[offer.index] = fit.view.get_view_projection();
      self.values.texels[offer.index] = fit.texel;
    }

    for (index, ticket) in std::mem::take(&mut self.band_offers) {
      let resolution: u32 = self.get_resolution(index);
      let cascade: &mut ShadowCascadeView = &mut self.cascades[index];
      let (Some(prefetch), Some(cut)) = (cascade.prefetch.as_mut(), cascade.band.as_mut()) else {
        continue;
      };

      if !scheduler.is_granted(ticket) {
        prefetch.waited += 1;

        continue;
      }

      let [x, y, width, height] = Self::get_band_region(prefetch.bands, resolution);

      ready(
        cut,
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
      ));
      prefetch.bands += 1;
      prefetch.waited = 0;
    }

    self.commit_frame_layers(encoder, frame);
  }
}
