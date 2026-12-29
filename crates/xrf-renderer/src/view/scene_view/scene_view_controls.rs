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
  /// Freezes the exposure at its current value, without metering, or lets it adapt again.
  pub(crate) fn freeze_exposure(&mut self, is_frozen: bool) {
    self.features.exposure.set_frozen(is_frozen);
  }

  /// Draws frames `step` apart however long each takes, or at their real times with `None`; adaptation and fades follow
  /// it.
  pub(crate) fn step_clock(&mut self, step: Option<Duration>) {
    self.clock.set_step(step);
  }

  /// Draws the next frames with everything that follows the level's clock held at `time`.
  pub(crate) fn hold_time(&mut self, time: LevelTime) {
    self.held_time = Some(time);
  }

  /// Resets all state kept between frames: the last frame's time and each unit's clocks, easings, noise and histories
  /// (`ViewRestart::Motion`).
  ///
  /// Later frames then depend only on the frames since, so two sequences from one time match.
  pub(crate) fn restart_motion(&mut self) {
    self.last_time = None;
    self.restart_units(ViewRestart::Motion);
  }

  /// Draws the next frames unresolved as `sample` of `samples` in the jitter sequence of a reference; `None` resolves
  /// them again.
  pub(crate) fn sample_reference(&mut self, reference: Option<(u32, u32)>) {
    self.features.resolve.set_reference(reference);
  }

  /// Records whether the scene could settle when this frame was prepared; only such a frame settles a cut
  /// (`ViewSettle`).
  pub(crate) fn set_scene_settleable(&mut self, is_settleable: bool) {
    self.settle.set_scene_settleable(is_settleable);
  }

  /// Returns this frame's motion for reprojection, none across one of the camera's `jumps`; a camera cut drops the
  /// units' histories (`ViewRestart::Cut`).
  pub(crate) fn next_motion(&mut self, view: &CameraView, jittered: Mat4, jumps: CameraJumps) -> ViewMotion {
    let motion: ViewMotion = self.features.resolve.next_motion(view, jittered, jumps);

    self.settle.see(jumps.declared);

    if self.features.resolve.is_camera_cut() {
      self.restart_units(ViewRestart::Cut);
    }

    motion
  }

  /// Drops the units' lit history (`ViewRestart::Light`) when `cuts` shows a change to other lighting since the last
  /// frame. Frames owed for it do not count towards a camera cut.
  pub(crate) fn follow_lighting(&mut self, cuts: u64) {
    if std::mem::replace(&mut self.lighting_cuts, cuts) != cuts {
      self.audit.end();
      self.restart_units(ViewRestart::Light);
    }
  }

  /// Sets this frame's fade to black, from 0 for none to 1 for full, while the camera's host covers a jump.
  pub(crate) fn set_fade(&mut self, fade: f32) {
    self.fade = fade.clamp(0.0, 1.0);
  }

  /// Returns whether the frame has faded fully to black.
  pub(crate) fn is_faded_out(&self) -> bool {
    self.fade >= 1.0
  }

  /// Passes `restart` to every unit of the view and discards the previous frame in its targets.
  fn restart_units(&mut self, restart: ViewRestart) {
    if let Some(targets) = &mut self.targets {
      targets.invalidate_previous();
    }

    for unit in self.list_units_mut() {
      unit.restart(restart);
    }
  }

  /// Iterates over every unit of the view.
  fn list_units_mut(&mut self) -> impl Iterator<Item = &mut dyn ViewFeature> {
    self.features.list_mut().into_iter().chain(self.stages.list_mut())
  }

  /// Returns the next frame's sample offset within a pixel, in drawn pixels with `y` down.
  ///
  /// It is jittered while frames are resolved temporally and the finished frame is shown, and zero otherwise. `dlss` is
  /// `Some` on a GPU that has DLSS.
  pub(crate) fn next_jitter(&mut self, options: &RenderViewOptions, ratio: f32, dlss: Option<&Dlss>) -> Vec2 {
    self.features.resolve.next_jitter(options, ratio, dlss)
  }

  /// Returns this frame's texture mip bias, as decided by `next_jitter`.
  pub(crate) fn get_texture_bias(&self) -> f32 {
    self.features.resolve.get_texture_bias()
  }

  /// Returns how far the view has settled after its camera's cuts.
  pub(crate) fn get_settle(&self) -> ViewSettle {
    self.settle
  }

  /// Drops the readbacks of a frame that was never submitted, its counts and its pick, and marks its time-sliced work
  /// to be drawn again.
  pub(crate) fn abandon_frame(&mut self) {
    for unit in self.list_units_mut() {
      unit.abandon_frame();
    }
  }
}
