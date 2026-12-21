use xrf_collections::HashSet;
use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderRect;

use crate::feature::lighting::shadows::atlas::level_light_shadows::{
  FACE_BUDGET, FACE_PASSES, FACE_SEED, FaceCandidate, FaceDraw, FaceDrawn, FaceDue, FaceKey, FaceSet, LevelLightShadows,
};
use crate::feature::lighting::shadows::atlas::light_shadow_entry::LightShadowEntry;
use crate::feature::lighting::shadows::atlas::light_shadow_face::LightShadowFace;
use crate::feature::lighting::shadows::atlas::light_shadow_set::LightShadowSet;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::scene::drawable::drawable_kinds::DrawableKinds;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::pass::view::camera_uniform::CameraUniform;

impl LevelLightShadows {
  /// Offers `scheduler` the faces wanting a draw this frame, the nearest lights' first, each once however many views
  /// asked for it, by their texels: one holding nothing yet or changed under within `STALE_WAIT_MOST` frames, at once
  /// where it leaves a light in view unlit or its view cut away, one swaying within `SWAY_WAIT_MOST`, one its light
  /// carried at once. `FACE_BUDGET` of them, and past it every such face due at once and every face a full frame owes,
  /// as many as the culls have slots; those left over are deferred (`ShadowCulls::defer`).
  pub(crate) fn offer(&mut self, scheduler: &mut TimeSliceScheduler) {
    self.candidates.sort_by(|a, b| {
      (a.order.is_away, a.order.is_current)
        .cmp(&(b.order.is_away, b.order.is_current))
        .then(a.order.by.compare(b.order.by))
    });
    let pressing: HashSet<FaceKey> = self
      .candidates
      .iter()
      .filter(|candidate| candidate.is_pressing)
      .map(|candidate| candidate.key)
      .collect();
    let mut queued: HashSet<FaceKey> = HashSet::new();
    let faces: Vec<FaceCandidate> = self
      .candidates
      .iter()
      .filter(|candidate| queued.insert(candidate.key))
      .enumerate()
      .filter(|(index, candidate)| *index < FACE_BUDGET || pressing.contains(&candidate.key))
      .map(|(_, candidate)| *candidate)
      .take(ShadowCulls::MOST_SLOTS)
      .collect();

    let offered: HashSet<FaceKey> = faces.iter().map(|candidate| candidate.key).collect();
    let mut deferred: usize = 0;

    // A pressing face past the slots is owed, drawn at once the next frame as one refused a slot is, and this frame
    // owes it: a cut's faces left over would otherwise wait their turn over the time slice.
    for key in pressing.difference(&offered) {
      if let Some(state) = self.get_face_mut(*key) {
        state.turn.defer();
        deferred += 1;
      }
    }

    self.deferred = deferred;
    self.queue.clear();

    for FaceCandidate { key, wait_most, .. } in faces {
      let Some(state) = self.get_face_mut(key) else {
        continue;
      };
      let texels: f32 = (state.tile.size as f32).powi(2);
      let job: TimeSliceJob = if wait_most == 0 {
        TimeSliceJob::new_now(&FACE_PASSES, FACE_SEED, texels)
      } else {
        TimeSliceJob::new_waiting(&FACE_PASSES, FACE_SEED, texels, wait_most)
      };

      state.turn.offer(scheduler, job);
      self.queue.push(key);
    }
  }

  /// Readies the faces `scheduler` granted (`prepare`), which `add_passes` then draws before the lights read them; then
  /// opens the next frame's asking.
  pub(crate) fn commit(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    granted: (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    self.prepare(device, encoder, frame, granted);
    self.begin();
  }

  /// Readies the faces `scheduler` granted this frame to be culled, each a view of `culls`, and drawn into their squares
  /// of the atlas, one not granted waiting a frame more, and lets a light's new faces take the place of its old once
  /// all are drawn; `encoder` takes what readying them writes.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    let scene = frame.scene;
    let contents: usize = scene.get_contents();

    self.due.clear();
    self.drawn.clear();
    self.hold_atlas(device);
    self.hold_statics(device);
    self.hold_translucents(device);
    culls.defer(std::mem::take(&mut self.deferred));

    if self.queue.is_empty() {
      return;
    }

    for key in std::mem::take(&mut self.queue) {
      let Some(entry) = self.entries.get_mut(&key.handle) else {
        continue;
      };
      // What sways in its reach, trees or a kind's leaning casters, splits it into what stands still, kept in its static
      // tile, and the trees over its copy: drawing it whole again for the grass alone redrew every caster.
      let is_split: bool = self.statics.is_some() && (entry.swaying > 0.0 || entry.casting_lean > 0.0);
      let casting: DrawableKinds = entry.casting;
      let set: Option<&mut LightShadowSet> = match key.set {
        FaceSet::Shown => entry.shown.as_mut(),
        FaceSet::Next => entry.next.as_mut(),
      };
      let Some(state) = set.and_then(|set| set.faces.get_mut(key.face)) else {
        continue;
      };

      if state.turn.take(scheduler) == 0 {
        continue;
      }

      let camera: CameraUniform = CameraUniform::new(
        &state.view,
        RenderRect {
          x: 0,
          y: 0,
          width: state.tile.size,
          height: state.tile.size,
        },
        Vec4::ZERO,
      );
      let view: usize = self.due.len();
      // With the frame's slots spent, as a cut's faces may spend them, it is owed the next frame.
      let Some(slot) = culls.add(encoder, &scene.cull, &camera.planes, ShadowCull::LightFace) else {
        state.turn.defer();

        continue;
      };

      self.views[view].write(encoder, &camera);
      let draw: FaceDraw = match (is_split, state.drawn_static) {
        (false, _) => FaceDraw::Whole,
        (true, None) => FaceDraw::Static,
        (true, Some(_)) => FaceDraw::Swaying,
      };

      state.drawn = Some(contents);
      state.drawn_at = frame.sway.time;
      state.casting = casting;

      if draw == FaceDraw::Static {
        state.drawn_static = Some(contents);
      }

      self.due.push(FaceDue {
        view,
        slot,
        tile: state.tile,
        draw,
        casting,
      });
      self.drawn.push(FaceDrawn {
        handle: key.handle,
        tile: state.tile,
      });
    }

    // A light's new faces, all drawn, take the place of its old.
    for entry in self.entries.values_mut() {
      if entry.next.as_ref().is_some_and(LightShadowSet::is_drawn) {
        if let Some(shown) = entry.shown.take() {
          Self::release_set(&mut self.allocator, shown);
        }

        entry.shown = entry.next.take();
      }
    }
  }

  /// A face of a light's shown set or its next.
  fn get_face_mut(&mut self, FaceKey { handle, set, face }: FaceKey) -> Option<&mut LightShadowFace> {
    let entry: &mut LightShadowEntry = self.entries.get_mut(&handle)?;
    let set: &mut LightShadowSet = match set {
      FaceSet::Shown => entry.shown.as_mut(),
      FaceSet::Next => entry.next.as_mut(),
    }?;

    set.faces.get_mut(face)
  }
}
