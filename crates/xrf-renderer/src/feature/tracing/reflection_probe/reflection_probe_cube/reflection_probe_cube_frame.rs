use xrf_math::glam::{Vec2, Vec3};

use crate::camera::camera_frustum::CameraFrustum;
use crate::camera::camera_view::CameraView;
use crate::contract::feature::tracing::render_reflection_probe_resolution::RenderReflectionProbeResolution;
use crate::contract::viewport::render_rect::RenderRect;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::tracing::reflection_probe::reflection_probe_band::ReflectionProbeBand;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::{
  BAND_PASSES, CubeOffer, DRAW_PASSES, FaceDrawn, FaceRedraw, LIGHT_PASSES, ReflectionProbeCube,
};
use crate::feature::tracing::reflection_probe::reflection_probe_faces::ReflectionProbeFaces;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::pass::view::camera_uniform::CameraUniform;

impl ReflectionProbeCube {
  /// Offers `scheduler` this frame's face, if one is due: a face drawn again band by band and now whole first, lit from
  /// where it was drawn; then one never drawn at this size, whole; then the next band of the face drawn again, or the
  /// first band of one the camera or the scene left behind, each after the last in turn, seen from where the
  /// viewport's camera stands; else, `REFRESH_SPACING` frames past the last face lit, one the sun turned from, then the
  /// one lit longest ago past `REFRESH_FRAMES`, lit again from where they were drawn.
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
    self.is_due = false;
    self.is_redrawn = false;
    self.band_due = None;
    self.offer = None;

    if self.faces.as_ref().is_none_or(|faces| faces.drawn != drawn) {
      self.faces = Some(ReflectionProbeFaces::new(device, drawn));
      self.drawn = [None; 6];
      self.redraw = None;
    }

    if !self.offer_finished(scheduler, size, to_sun)
      && !self.offer_undrawn(scheduler, size, camera, texels)
      && !self.offer_band(scheduler, frame, texels)
    {
      self.offer_relit(scheduler, to_sun);
    }
  }

  /// The faces in the turn they are taken in, the one after the last first.
  fn list_faces(&self) -> impl Iterator<Item = u32> + use<> {
    let last: u32 = self.face;

    (1..=6).map(move |step| (last + step) % 6)
  }

  /// Gives a face now drawn whole into the spare its place, offering it lit from there at once; answers whether one was.
  fn offer_finished(&mut self, scheduler: &mut TimeSliceScheduler, size: u32, to_sun: Vec3) -> bool {
    let Some(redraw) = self.redraw.take_if(|redraw| redraw.parts == ReflectionProbeBand::PARTS) else {
      return false;
    };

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
    self.offer_light(scheduler, redraw.face, redraw.position);

    true
  }

  /// Offers the next face never drawn at this `size`, whole, its `texels` from where the `camera` stands; answers
  /// whether one was left.
  fn offer_undrawn(&mut self, scheduler: &mut TimeSliceScheduler, size: u32, camera: Vec3, texels: f32) -> bool {
    let Some(face) = self
      .list_faces()
      .find(|face| self.drawn[*face as usize].is_none_or(|it| it.size != size))
    else {
      return false;
    };
    let job: TimeSliceJob = TimeSliceJob::new_now(&DRAW_PASSES, Self::DRAW_SEED, texels);

    self.offer = Some((
      scheduler.offer(job),
      CubeOffer::Face {
        face,
        is_redrawn: true,
        position: camera,
      },
    ));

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
            waited: 0,
          })
      });

    let Some(redraw) = self.redraw else {
      return false;
    };
    let left: u32 = ReflectionProbeBand::PARTS - redraw.parts;
    let job: TimeSliceJob = TimeSliceJob::new_waiting(
      &BAND_PASSES[redraw.face as usize],
      Self::DRAW_SEED,
      texels * left as f32 / ReflectionProbeBand::PARTS as f32,
      redraw.waited,
      Self::BAND_WAIT_MOST,
    )
    .in_parts(left, Self::PARTS_LEAST);

    self.offer = Some((scheduler.offer(job), CubeOffer::Band));

    true
  }

  /// Offers the next face the sun turned from, or the one lit longest ago past `REFRESH_FRAMES`, lit again from where it
  /// was drawn, once `REFRESH_SPACING` frames passed since any was lit.
  fn offer_relit(&mut self, scheduler: &mut TimeSliceScheduler, to_sun: Vec3) {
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

    if let Some(face) = turned.or(aged)
      && let Some(drawn) = self.drawn[face as usize]
    {
      self.offer_light(scheduler, face, drawn.position);
    }
  }

  /// Offers `face` lit again from where it was drawn.
  fn offer_light(&mut self, scheduler: &mut TimeSliceScheduler, face: u32, position: Vec3) {
    let job: TimeSliceJob = TimeSliceJob::new_now(&LIGHT_PASSES, Self::LIGHT_SEED, 1.0);

    self.offer = Some((
      scheduler.offer(job),
      CubeOffer::Face {
        face,
        is_redrawn: false,
        position,
      },
    ));
  }

  /// Readies what `scheduler` granted of this frame's offer: a face's camera, looking down its axis with the up a cube
  /// texture's face lays its texels by, or a band's of the parts granted, the same narrowed to their columns; a band not
  /// granted waits a frame more. `encoder` takes what readying it writes.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    probe: RenderReflectionProbeResolution,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    let scene = frame.scene;

    self.slot = None;

    let Some((ticket, offer)) = self.offer.take() else {
      return;
    };
    let granted: u32 = scheduler.get_granted_parts(ticket);
    let size: u32 = probe.get_size();
    let drawn: u32 = Self::get_drawn_size(size);

    match offer {
      CubeOffer::Band => self.commit_band(encoder, frame, culls, drawn, granted),
      CubeOffer::Face {
        face,
        is_redrawn,
        position,
      } => {
        if granted == 0 {
          return;
        }

        let to_sun: Vec3 = -frame.sun_direction;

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

        if is_redrawn {
          self.slot = Some(culls.add(encoder, &scene.cull, &camera.planes, ShadowCull::Cascade));
        }

        self.face_view.write(encoder, &camera);

        self.face = face;
        self.to_sun = to_sun;
        self.size = size;
        self.is_due = true;
        self.is_redrawn = is_redrawn;
        self.drawn[face as usize] = Some(FaceDrawn {
          position,
          contents: match self.drawn[face as usize] {
            Some(it) if !is_redrawn => it.contents,
            _ => scene.get_contents(),
          },
          size,
          to_sun,
          lit: self.frame,
        });
      }
    }
  }

  /// Readies a band of the face drawn again, as many parts as were `granted` of a face `drawn` texels across; none where
  /// it waits a frame more.
  fn commit_band(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    culls: &mut ShadowCulls,
    drawn: u32,
    granted: u32,
  ) {
    let Some(redraw) = self.redraw.as_mut() else {
      return;
    };

    if granted == 0 {
      redraw.waited += 1;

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

    self.slot = Some(culls.add(encoder, &frame.scene.cull, &camera.planes, ShadowCull::Cascade));
    self.band_view.write(encoder, &camera);

    // A band short of its least still waits, so a face granted a part at a time keeps the least's pace.
    let least: u32 = Self::PARTS_LEAST.min(ReflectionProbeBand::PARTS - redraw.parts);

    self.band_due = Some(band);
    redraw.parts += granted;
    redraw.waited = if granted >= least { 0 } else { redraw.waited + 1 };
  }
}
