use std::time::Duration;

use xrf_dlss::Dlss;
use xrf_math::glam::{Mat4, Vec2};

use crate::camera::camera_view::CameraView;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::feature::view::view_restart::ViewRestart;
use crate::pass::view::view_motion::ViewMotion;
use crate::scene::level::view::scene_view::SceneView;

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

  /// This frame's motion for reprojection; on a camera cut the units drop their histories (`ViewRestart::Cut`).
  pub(crate) fn next_motion(&mut self, view: &CameraView, jittered: Mat4) -> ViewMotion {
    let motion: ViewMotion = self.features.resolve.next_motion(view, jittered);

    if self.features.resolve.is_camera_cut() {
      self.restart_units(ViewRestart::Cut);
    }

    motion
  }

  /// Passes `restart` to every unit of the view.
  fn restart_units(&mut self, restart: ViewRestart) {
    for unit in self.features.list_mut().into_iter().chain(self.stages.list_mut()) {
      unit.restart(restart);
    }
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

  /// Drops what a frame that was never submitted copied out for reading back, its counts and its pick, and forgets the
  /// time-sliced work it drew, which draws again.
  pub(crate) fn abandon_frame(&mut self) {
    self.features.statics.abandon_stats();
    self.features.statics.abandon_frame();
    self.features.resolve.abandon_frame();
    self.features.grass.abandon_stats();
    self.features.water.abandon_visibility();
    self.features.lights.abandon_report();
    self.features.reflections.abandon_demand();
    self.stages.effects.abandon_frame();
    self.features.exposure.abandon_readback();
    self.features.pick.abandon();
    // What the frame drew of the time-sliced work was never drawn.
    self.features.shadows.abandon_frame();
    self.features.movable.abandon_frame();
    self.features.reflection_probe.abandon_frame();
    self.features.sky.abandon_frame();

    if let Some(rain_shadow_map) = &mut self.features.rain_shadow_map {
      rain_shadow_map.abandon_frame();
    }

    if let Some(level_surface) = &mut self.features.level_surface {
      level_surface.abandon_frame();
    }
  }
}
