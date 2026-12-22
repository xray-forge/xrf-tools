use std::time::Duration;

use xrf_dlss::Dlss;
use xrf_math::glam::{Mat4, Vec2};
use xrf_renderer_contract::{CameraJumps, CameraView, RenderViewOptions};

use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::pass::view::view_motion::ViewMotion;
use crate::scene::level::level_time::LevelTime;
use crate::view::scene_view::SceneView;
use crate::view::view_settle::ViewSettle;

impl SceneView {
  /// Holds its exposure where it stands, metered no more, or lets it adapt again.
  pub(crate) fn freeze_exposure(&mut self, is_frozen: bool) {
    self.features.exposure.set_frozen(is_frozen);
  }

  /// Draws its frames `step` apart, however long each takes, or, none, at the time each is drawn: what adapts or fades
  /// over its frames moves by it.
  pub(crate) fn step_clock(&mut self, step: Option<Duration>) {
    self.clock.set_step(step);
  }

  /// Draws its next frames with all that moves by the level's clock standing still at `time`.
  pub(crate) fn hold_time(&mut self, time: LevelTime) {
    self.held_time = Some(time);
  }

  /// Restarts everything carried between frames: the last frame's time and each unit's clocks, easings, noise and
  /// histories (`ViewRestart::Motion`).
  ///
  /// What it draws afterwards depends only on the frames since, so two sequences from one time match.
  pub(crate) fn restart_motion(&mut self) {
    self.last_time = None;
    self.restart_units(ViewRestart::Motion);
  }

  /// Draws its next frames as a reference's `sample` of `samples`: unresolved, at that place of the jitter's
  /// sequence; none resolves them again.
  pub(crate) fn sample_reference(&mut self, reference: Option<(u32, u32)>) {
    self.features.resolve.set_reference(reference);
  }

  /// Notes whether its scene was ready as this frame was prepared: only such a frame lands its cut (`ViewSettle`).
  pub(crate) fn set_scene_ready(&mut self, is_ready: bool) {
    self.settle.set_scene_ready(is_ready);
  }

  /// This frame's motion for reprojection after the camera's `jumps`, none across one; on a camera cut the units drop
  /// their histories (`ViewRestart::Cut`).
  pub(crate) fn next_motion(&mut self, view: &CameraView, jittered: Mat4, jumps: CameraJumps) -> ViewMotion {
    let motion: ViewMotion = self.features.resolve.next_motion(view, jittered, jumps);

    self.settle.see(jumps.declared);

    if self.features.resolve.is_camera_cut() {
      self.restart_units(ViewRestart::Cut);
    }

    motion
  }

  /// Drops what its units hold lit by the lighting before (`ViewRestart::Light`) where it cut to another since the last
  /// frame, as its `cuts` tell; what they owe for it is no cut's of the camera.
  pub(crate) fn follow_lighting(&mut self, cuts: u64) {
    if std::mem::replace(&mut self.lighting_cuts, cuts) != cuts {
      self.audit.end();
      self.restart_units(ViewRestart::Light);
    }
  }

  /// Fades this frame to black by `fade`, from 0 for none to 1 whole, as its camera's host covers a jump.
  pub(crate) fn set_fade(&mut self, fade: f32) {
    self.fade = fade.clamp(0.0, 1.0);
  }

  /// Whether its frame fades to black whole, so nothing of it is seen.
  pub(crate) fn is_faded_out(&self) -> bool {
    self.fade >= 1.0
  }

  /// Passes `restart` to every unit of the view, whose targets hold nothing of the frame before either.
  fn restart_units(&mut self, restart: ViewRestart) {
    if let Some(targets) = &mut self.targets {
      targets.invalidate_previous();
    }

    for unit in self.list_units_mut() {
      unit.restart(restart);
    }
  }

  /// Every unit of the view.
  fn list_units_mut(&mut self) -> impl Iterator<Item = &mut dyn ViewFeature> {
    self.features.list_mut().into_iter().chain(self.stages.list_mut())
  }

  /// Where the next frame's samples sit within their pixels, in drawn pixels, `y` down, on a GPU that has DLSS where
  /// `dlss` gives it: jittered while it resolves frames temporally and shows the finished frame, still otherwise.
  pub(crate) fn next_jitter(&mut self, options: &RenderViewOptions, ratio: f32, dlss: Option<&Dlss>) -> Vec2 {
    self.features.resolve.next_jitter(options, ratio, dlss)
  }

  /// The mip bias the surfaces' textures are read at this frame, as `next_jitter` decided it.
  pub(crate) fn get_texture_bias(&self) -> f32 {
    self.features.resolve.get_texture_bias()
  }

  /// How far it has caught up with its camera's cuts.
  pub(crate) fn get_settle(&self) -> ViewSettle {
    self.settle
  }

  /// Drops what a frame that was never submitted copied out for reading back, its counts and its pick, and forgets the
  /// time-sliced work it drew, which draws again.
  pub(crate) fn abandon_frame(&mut self) {
    for unit in self.list_units_mut() {
      unit.abandon_frame();
    }
  }
}
