use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{CameraFrustum, CameraView, RenderRect, RenderReflectionProbeResolution};

use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::tracing::reflection_probe::reflection_probe_band::ReflectionProbeBand;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::{
  BAND_PASSES, CubeOffer, DRAW_PASSES, FaceDrawn, FaceDue, FaceRedraw, LIGHT_PASSES, ReflectionProbeCube,
};
use crate::feature::tracing::reflection_probe::reflection_probe_faces::ReflectionProbeFaces;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::pass::view::camera_uniform::CameraUniform;

impl ReflectionProbeCube {
  /// Offers `scheduler` this frame's faces, if any is due: every face it holds first, lit again together, where the
  /// lighting cut to another; then a face drawn again band by band and now whole, lit from where it was drawn; then
  /// every face never drawn at this size or forgotten by a cut, whole, together; then the next band of the face drawn
  /// again, or the first band of one the camera or the scene left behind, each after the last in turn, seen from where
  /// the viewport's camera stands; else, `REFRESH_SPACING` frames past the last face lit, one the sun turned from, then
  /// the one lit longest ago past `REFRESH_FRAMES`, lit again from where they were drawn.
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
    }

    // A cut leaves every face showing where the camera was: each is drawn again whole as one never drawn is.
    if std::mem::take(&mut self.is_cut) {
      self.drawn = [None; 6];
      self.redraw = None;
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

  /// The faces in the turn they are taken in, the one after the last first.
  fn list_faces(&self) -> impl Iterator<Item = u32> + use<> {
    let last: u32 = self.face;

    (1..=6).map(move |step| (last + step) % 6)
  }

  /// The six faces, `face` alone of them set.
  fn mask_face(face: u32) -> [bool; 6] {
    std::array::from_fn(|index| index == face as usize)
  }

  /// Gives a face now drawn whole into the spare its place, which has it lit there at once; answers the one it gave.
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

  /// Offers every face never drawn at this `size`, whole and together, each its `texels`, from where the `camera`
  /// stands, as one job, whose cost the timer learns from all its faces' passes; answers whether one was left. Any but
  /// a full cube's first frame is a cut's or a new size's, whose faces would otherwise show the old place or none.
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

  /// Offers the next band of the face drawn again, or the first of the next one the camera or the scene left behind; one
  /// whose contents changed meanwhile is let go. Answers whether a face is drawn again.
  fn offer_band(&mut self, scheduler: &mut TimeSliceScheduler, frame: &ShadowFrame<'_>, texels: f32) -> bool {
    let scene = frame.scene;
    let camera: Vec3 = frame.camera.position;
    // Whether a face seen from `position` still holds what the scene held at `contents`.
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
    let left: u32 = ReflectionProbeBand::PARTS - redraw.parts;
    let job: TimeSliceJob = TimeSliceJob::new_waiting(
      &BAND_PASSES[redraw.face as usize],
      Self::DRAW_SEED,
      texels * left as f32 / ReflectionProbeBand::PARTS as f32,
      Self::BAND_WAIT_MOST,
    )
    .in_parts(left, Self::PARTS_LEAST);

    redraw.turn.offer(scheduler, job);
    self.offer = Some(CubeOffer::Band);

    true
  }

  /// Offers the next face the sun turned from, or the one lit longest ago past `REFRESH_FRAMES`, lit again from where it
  /// was drawn, once `REFRESH_SPACING` frames passed since any was lit.
  fn offer_refresh(&mut self, scheduler: &mut TimeSliceScheduler, to_sun: Vec3) {
    let age = |face: u32| self.drawn[face as usize].map_or(0, |it| self.frame.wrapping_sub(it.lit));

    if (0..6).any(|face| self.drawn[face as usize].is_some() && age(face) < Self::REFRESH_SPACING) {
      return;
    }

    let turned: Option<u32> = self
      .list_faces()
      .find(|face| self.drawn[*face as usize].is_some_and(|it: FaceDrawn| it.to_sun.dot(to_sun) < Self::SUN_TURNED));
    let aged: Option<u32> = (0..6)
      .filter(|face| age(*face) >= Self::REFRESH_FRAMES)
      .max_by_key(|face| age(*face));

    if let Some(face) = turned.or(aged) {
      self.offer_light(scheduler, Self::mask_face(face));
    }
  }

  /// Offers `faces` lit again together, each from where it was drawn.
  fn offer_light(&mut self, scheduler: &mut TimeSliceScheduler, faces: [bool; 6]) {
    let count: usize = faces.iter().filter(|is_lit| **is_lit).count();
    let job: TimeSliceJob = TimeSliceJob::new_now(&LIGHT_PASSES, Self::LIGHT_SEED, count as f32);

    self.offer = Some(CubeOffer::Faces {
      ticket: scheduler.offer(job),
      faces,
      redrawn_at: None,
    });
  }

  /// Readies what `scheduler` granted of this frame's offer: each face's camera, looking down its axis with the up a
  /// cube texture's face lays its texels by, or a band's of the parts granted, the same narrowed to their columns; a
  /// band not granted waits a frame more. A face drawn whole the culls have no slot left for stays undrawn, offered
  /// again at once next frame; a band so refused is owed. `encoder` takes what readying it writes.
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

    let CubeOffer::Faces {
      ticket,
      faces,
      redrawn_at,
    } = offer
    else {
      self.commit_band(encoder, frame, (scheduler, culls), drawn);

      return;
    };

    if !scheduler.is_granted(ticket) {
      return;
    }

    let to_sun: Vec3 = -frame.sun_direction;

    self.to_sun = to_sun;
    self.size = size;
    self.is_redrawn = redrawn_at.is_some();

    for face in (0..6_u32).filter(|face| faces[*face as usize]) {
      let kept: Option<FaceDrawn> = self.drawn[face as usize];
      let Some(position) = redrawn_at.or(kept.map(|it| it.position)) else {
        continue;
      };
      let camera: CameraUniform = CameraUniform::new(
        &Self::create_view(face, position),
        RenderRect {
          x: 0,
          y: 0,
          width: drawn,
          height: drawn,
        },
        frame.switches,
      );
      let slot: Option<u32> = if self.is_redrawn {
        let Some(slot) = culls.add(encoder, &scene.cull, &camera.planes, ShadowCull::Cascade) else {
          continue;
        };

        Some(slot)
      } else {
        None
      };

      self.face_views[face as usize].write(encoder, &camera);
      self.due.push(FaceDue { face, slot });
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

  /// Readies a band of the face drawn again, as many parts as `scheduler` granted of a face `drawn` texels across; none
  /// where it waits a frame more.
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
