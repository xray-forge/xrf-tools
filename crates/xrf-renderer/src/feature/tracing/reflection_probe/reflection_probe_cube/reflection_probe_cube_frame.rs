use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{CameraFrustum, CameraView, RenderRect, RenderReflectionProbeResolution};

use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::tracing::reflection_probe::reflection_probe_band::ReflectionProbeBand;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::{
  BAND_PASSES, CubeOffer, DRAW_PASSES, FaceDrawn, FaceDue, FaceRedraw, FaceRelight, LIGHT_PASSES, ReflectionProbeCube,
};
use crate::feature::tracing::reflection_probe::reflection_probe_faces::ReflectionProbeFaces;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::pass::view::camera_uniform::CameraUniform;

impl ReflectionProbeCube {
  /// Offers `scheduler` this frame's faces, the first of these that is due:
  ///
  /// 1. Every held face relit together, after a lighting cut.
  /// 2. A redrawn face whose bands are complete, lit from where it was drawn.
  /// 3. Every missing face, drawn whole together, after a cut or at a new size.
  /// 4. The next band of the redrawn face, or the first band of the next face that the camera or the scene left behind.
  /// 5. The next band of the relit face, or the first of a face the sun turned from, or of the one lit longest ago past
  ///    `REFRESH_FRAMES`.
  pub(crate) fn offer(
    &mut self,
    device: &wgpu::Device,
    frame: &ShadowFrame<'_>,
    probe: RenderReflectionProbeResolution,
    scheduler: &mut TimeSliceScheduler,
  ) {
    let size: u32 = probe.get_size();
    let drawn: u32 = Self::get_drawn_size(size);
    let camera: Vec3 = frame.camera.position;
    let to_sun: Vec3 = -frame.sun_direction;
    let texels: f32 = (drawn as f32).powi(2);

    self.frame = self.frame.wrapping_add(1);
    self.is_active = true;
    self.due.clear();
    self.is_redrawn = false;
    self.is_completing = false;
    self.band_due = None;
    self.offer = None;

    if self.faces.as_ref().is_none_or(|faces| faces.drawn != drawn) {
      self.faces = Some(ReflectionProbeFaces::new(device, drawn));
      self.drawn = [None; 6];
      self.redraw = None;
      self.relight = None;
    }

    // After a cut every face shows the old place, so each counts as never drawn.
    if std::mem::take(&mut self.is_cut) {
      self.drawn = [None; 6];
      self.redraw = None;
      self.relight = None;
    }

    let finished: Option<u32> = self.swap_finished(size, to_sun);
    let held: [bool; 6] = self.drawn.map(|drawn| drawn.is_some_and(|it| it.size == size));

    if std::mem::take(&mut self.is_relit) && held.contains(&true) {
      self.offer_light(scheduler, held);
    } else if let Some(face) = finished {
      self.offer_light(scheduler, Self::mask_face(face));
    } else if !self.offer_undrawn(scheduler, size, camera, texels) && !self.offer_band(scheduler, frame, texels) {
      self.offer_refresh(scheduler, to_sun);
    }
  }

  /// Lists the faces in turn, starting after the last one lit.
  fn list_faces(&self) -> impl Iterator<Item = u32> + use<> {
    let last: u32 = self.face;

    (1..=6).map(move |step| (last + step) % 6)
  }

  /// Returns a mask of the six faces with only `face` set.
  fn mask_face(face: u32) -> [bool; 6] {
    std::array::from_fn(|index| index == face as usize)
  }

  /// Moves a completed redraw from the spare into its face's place, to be lit at once. Returns the face, if there was
  /// one.
  fn swap_finished(&mut self, size: u32, to_sun: Vec3) -> Option<u32> {
    let redraw: FaceRedraw = self
      .redraw
      .take_if(|redraw| redraw.parts == ReflectionProbeBand::PARTS)?;

    if let Some(faces) = &mut self.faces {
      faces.swap(redraw.face);
    }

    self.drawn[redraw.face as usize] = Some(FaceDrawn {
      position: redraw.position,
      contents: redraw.contents,
      size,
      to_sun,
      lit: self.frame,
    });

    Some(redraw.face)
  }

  /// Offers every face missing at this `size`, drawn whole together from the `camera`, and returns whether any was
  /// missing. Each face is `texels` large, and the timer learns the job's cost from all their passes.
  fn offer_undrawn(&mut self, scheduler: &mut TimeSliceScheduler, size: u32, camera: Vec3, texels: f32) -> bool {
    let faces: [bool; 6] = std::array::from_fn(|face| self.drawn[face].is_none_or(|it| it.size != size));
    let count: usize = faces.iter().filter(|is_undrawn| **is_undrawn).count();

    if count == 0 {
      return false;
    }

    let job: TimeSliceJob = TimeSliceJob::new_now(&DRAW_PASSES, Self::DRAW_SEED, texels * count as f32);

    self.offer = Some(CubeOffer::Faces {
      ticket: scheduler.offer(job),
      faces,
      redrawn_at: Some(camera),
    });
    self.is_completing = true;

    true
  }

  /// Offers the next band of the redrawn face, or the first of the next face the camera or the scene left behind. Drops
  /// a redraw whose contents changed meanwhile. Returns whether a band was offered.
  fn offer_band(&mut self, scheduler: &mut TimeSliceScheduler, frame: &ShadowFrame<'_>, texels: f32) -> bool {
    let scene = frame.scene;
    let camera: Vec3 = frame.camera.position;
    // Whether the scene a face sees from `position` is unchanged since `contents`.
    let is_unchanged = |face: u32, position: Vec3, contents: usize| {
      let frustum: CameraFrustum = Self::create_view(face, position).get_frustum();

      !scene.is_changed_since(contents, |sphere| frustum.reaches(sphere))
    };

    self.redraw = self
      .redraw
      .filter(|redraw| is_unchanged(redraw.face, redraw.position, redraw.contents))
      .or_else(|| {
        self
          .list_faces()
          .find(|face| {
            self.drawn[*face as usize].is_some_and(|it: FaceDrawn| {
              it.position.distance(camera) > Self::MOVED || !is_unchanged(*face, it.position, it.contents)
            })
          })
          .map(|face| FaceRedraw {
            face,
            position: camera,
            contents: scene.get_contents(),
            parts: 0,
            turn: TimeSliceTurn::default(),
          })
      });

    let Some(redraw) = &mut self.redraw else {
      return false;
    };
    let parts: u32 = (ReflectionProbeBand::PARTS - redraw.parts).min(self.band_parts_most);
    let job: TimeSliceJob = TimeSliceJob::new_waiting(
      &BAND_PASSES[redraw.face as usize],
      Self::DRAW_SEED,
      texels * parts as f32 / ReflectionProbeBand::PARTS as f32,
      Self::BAND_WAIT_MOST,
    )
    .in_parts(parts, Self::PARTS_LEAST);

    redraw.turn.offer(scheduler, job);
    self.offer = Some(CubeOffer::Band);

    true
  }

  /// Offers the next band of the relit face, or else the first of the next face to relight: one the sun turned from, or
  /// the one lit longest ago past `REFRESH_FRAMES`.
  fn offer_refresh(&mut self, scheduler: &mut TimeSliceScheduler, to_sun: Vec3) {
    let age = |face: u32| self.drawn[face as usize].map_or(0, |it| self.frame.wrapping_sub(it.lit));

    let turned: Option<u32> = self
      .list_faces()
      .find(|face| self.drawn[*face as usize].is_some_and(|it: FaceDrawn| it.to_sun.dot(to_sun) < Self::SUN_TURNED));
    let aged: Option<u32> = (0..6)
      .filter(|face| age(*face) >= Self::REFRESH_FRAMES)
      .max_by_key(|face| age(*face));

    self.relight = self
      .relight
      .or_else(|| turned.or(aged).map(|face| FaceRelight { face, to_sun, step: 0 }));

    if let Some(relight) = self.relight {
      let band: ReflectionProbeBand = relight.get_band();
      let share: f32 = band.parts as f32 / ReflectionProbeBand::PARTS as f32;

      self.offer = Some(CubeOffer::Relight(scheduler.offer(TimeSliceJob::new_now(
        &LIGHT_PASSES,
        Self::LIGHT_SEED,
        share,
      ))));
    }
  }

  /// Offers `faces` relit together, each from where it was drawn.
  fn offer_light(&mut self, scheduler: &mut TimeSliceScheduler, faces: [bool; 6]) {
    let count: usize = faces.iter().filter(|is_lit| **is_lit).count();
    let job: TimeSliceJob = TimeSliceJob::new_now(&LIGHT_PASSES, Self::LIGHT_SEED, count as f32);

    self.offer = Some(CubeOffer::Faces {
      ticket: scheduler.offer(job),
      faces,
      redrawn_at: None,
    });
  }

  /// Prepares the part of this frame's offer that `scheduler` granted: each face's camera, or a band's narrowed to the
  /// columns of the parts granted. `encoder` takes the writes.
  ///
  /// A band not granted waits another frame. A whole face without a free cull slot stays missing and is offered again
  /// next frame, and a band without one is owed.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    probe: RenderReflectionProbeResolution,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    let scene = frame.scene;

    self.band_slot = None;

    let Some(offer) = self.offer.take() else {
      return;
    };
    let size: u32 = probe.get_size();
    let drawn: u32 = Self::get_drawn_size(size);

    let (ticket, faces, redrawn_at): (TimeSliceTicket, [bool; 6], Option<Vec3>) = match offer {
      CubeOffer::Faces {
        ticket,
        faces,
        redrawn_at,
      } => (ticket, faces, redrawn_at),
      CubeOffer::Band => {
        self.commit_band(encoder, frame, (scheduler, culls), drawn);

        return;
      }
      CubeOffer::Relight(ticket) => {
        if scheduler.is_granted(ticket) {
          self.commit_relight(encoder, frame, size);
        }

        return;
      }
    };

    if !scheduler.is_granted(ticket) {
      return;
    }

    let to_sun: Vec3 = -frame.sun_direction;

    self.to_sun = to_sun;
    self.size = size;
    self.is_redrawn = redrawn_at.is_some();
    // A face lit whole needs no more of its bands.
    self.relight = self.relight.filter(|relight| !faces[relight.face as usize]);

    for face in (0..6_u32).filter(|face| faces[*face as usize]) {
      let kept: Option<FaceDrawn> = self.drawn[face as usize];
      let Some(position) = redrawn_at.or(kept.map(|it| it.position)) else {
        continue;
      };
      let camera: CameraUniform = Self::create_face_camera(&Self::create_view(face, position), drawn, frame.switches);
      let slot: Option<u32> = if self.is_redrawn {
        let Some(slot) = culls.add(encoder, &scene.cull, &camera.planes, ShadowCull::Cascade) else {
          continue;
        };

        Some(slot)
      } else {
        None
      };

      self.face_views[face as usize].write(encoder, &camera);
      self.due.push(FaceDue {
        face,
        band: ReflectionProbeBand::WHOLE,
        slot,
      });
      self.face = face;
      self.drawn[face as usize] = Some(FaceDrawn {
        position,
        contents: match kept {
          Some(it) if !self.is_redrawn => it.contents,
          _ => scene.get_contents(),
        },
        size,
        to_sun,
        lit: self.frame,
      });
    }
  }

  /// Prepares the next band of the relit face, in a cube `size` texels a side. Its first band counts as the face's
  /// light, so the faces after it keep their pace.
  fn commit_relight(&mut self, encoder: &mut FrameEncoder, frame: &ShadowFrame<'_>, size: u32) {
    let Some(relight) = self.relight.take() else {
      return;
    };
    let Some(kept) = &mut self.drawn[relight.face as usize] else {
      return;
    };

    if relight.step == 0 {
      kept.to_sun = relight.to_sun;
      kept.lit = self.frame;
    }

    let view: CameraView = Self::create_view(relight.face, kept.position);
    let camera: CameraUniform = Self::create_face_camera(&view, Self::get_drawn_size(size), frame.switches);

    self.face_views[relight.face as usize].write(encoder, &camera);
    self.due.push(FaceDue {
      face: relight.face,
      band: relight.get_band(),
      slot: None,
    });
    self.to_sun = relight.to_sun;
    self.size = size;
    self.face = relight.face;
    self.relight = relight.advance();
  }

  /// Creates the camera of a whole face seen by `view`, `drawn` texels a side.
  fn create_face_camera(view: &CameraView, drawn: u32, switches: Vec4) -> CameraUniform {
    CameraUniform::new(
      view,
      RenderRect {
        x: 0,
        y: 0,
        width: drawn,
        height: drawn,
      },
      switches,
    )
  }

  /// Prepares as many parts of the redrawn face as `scheduler` granted, for a face `drawn` texels across. Returns
  /// `None` when the band waits another frame.
  fn commit_band(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
    drawn: u32,
  ) {
    let Some(redraw) = self.redraw.as_mut() else {
      return;
    };

    let granted: u32 = redraw.turn.take(scheduler);

    if granted == 0 {
      return;
    }

    let band: ReflectionProbeBand = ReflectionProbeBand {
      first: redraw.parts,
      parts: granted,
    };
    let [x, y, width, height] = band.get_region(drawn);
    let view: CameraView = Self::create_view(redraw.face, redraw.position).narrow_to(
      Vec2::new(
        (2 * x + width) as f32 / drawn as f32 - 1.0,
        1.0 - (2 * y + height) as f32 / drawn as f32,
      ),
      Vec2::new(2.0 * width as f32 / drawn as f32, 2.0 * height as f32 / drawn as f32),
    );
    let camera: CameraUniform = CameraUniform::new(
      &view,
      RenderRect {
        x: x.cast_signed(),
        y: y.cast_signed(),
        width,
        height,
      },
      frame.switches,
    );

    let Some(slot) = culls.add(encoder, &frame.scene.cull, &camera.planes, ShadowCull::Cascade) else {
      redraw.turn.defer();

      return;
    };

    self.band_slot = Some(slot);
    self.band_view.write(encoder, &camera);

    self.band_due = Some(band);
    redraw.parts += granted;
  }
}
