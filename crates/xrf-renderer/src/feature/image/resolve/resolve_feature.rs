use std::time::{Duration, Instant};

use xrf_dlss::{Dlss, DlssRaySettings, DlssUpscalerSettings};
use xrf_math::glam::{Mat4, Vec2, Vec3};
use xrf_renderer_contract::{
  CameraJump, CameraJumps, CameraView, RenderAntialiasing, RenderAppliedReport, RenderDebugView,
  RenderUpscalingSettings, RenderViewOptions,
};

use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::image::resolve::resolve::Resolve;
use crate::feature::image::resolve::temporal_jitter::TemporalJitter;
use crate::feature::image::resolve::upscale::sharpening_place::SharpeningPlace;
use crate::feature::image::resolve::upscale::upscale_stage::UpscaleStage;
use crate::feature::image::resolve::upscale::upscale_uniform::UpscaleUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::pass::view::view_motion::ViewMotion;

mod resolve_feature_prepare;
mod resolve_feature_record;

/// Resolve of a view's frame into the image its viewport shows: the temporal resolve from the drawn size to the
/// output's, then EASU's upscale or the box downscale to the viewport's, and RCAS's sharpening.
pub(crate) struct ResolveFeature {
  jitter: TemporalJitter,
  /// Offset of this frame's samples within their pixels; the next field is the jitter's phase count.
  offset: Vec2,
  phases: u32,
  /// Temporal antialiasing in use while the view shows its final frame, or FSR while it shows one of FSR's debug views.
  temporal: Option<RenderAntialiasing>,
  /// FSR debug view shown in place of the resolved frame.
  fsr_view: Option<RenderDebugView>,
  /// Texture mip bias of this frame (`get_texture_bias`).
  texture_bias: f32,
  resolve: Option<Resolve>,
  upscaling: RenderUpscalingSettings,
  /// Whether the view uses physical light, which decides the ray reconstruction model when NVIDIA's default is
  /// requested.
  is_light_linear: bool,
  /// Size the frame is resolved at.
  resolved: (u32, u32),
  /// Viewport's size while the shown frame is separate from the drawn one (`is_rescaled`), used for the rescaled and
  /// sharpened textures.
  shown_size: Option<(u32, u32)>,
  /// Whether this frame may write the rescaled frame (`is_upscale_written`).
  is_upscaled: bool,
  /// Stage that rescales the frame to the viewport's size, if the sizes differ.
  rescale: Option<UpscaleStage>,
  /// Place where the shown frame is sharpened: somewhere when it is drawn smaller than the viewport or resolved
  /// temporally, with a sharpness set.
  sharpening: SharpeningPlace,
  upscale: UpscaleUniform,
  /// Last frame's view and unjittered view projection, from which motion is measured.
  motion_previous: Option<(Mat4, Mat4)>,
  /// Last frame's jittered view projection, by which its targets are reprojected.
  view_projection_previous: Option<Mat4>,
  /// Number of frames gathered by the temporal resolve, which rotates screen-space noise.
  noise_frame: u32,
  /// Time the view was last prepared; the next field is the time since the one before, which DLSS weighs its history
  /// by.
  prepared_at: Option<Instant>,
  frame_time: Duration,
  /// DLSS settings last refused; FSR is used until they change.
  refused: Option<DlssUpscalerSettings>,
  /// Ray reconstruction settings last refused; super resolution is used until they change.
  refused_rays: Option<DlssRaySettings>,
  /// Reference sample to draw and the number of samples, unresolved at that place of the jitter's sequence.
  reference: Option<(u32, u32)>,
  /// Last camera's position and direction, from which an undeclared cut is detected (`is_cut`); the next field holds
  /// its declared jumps.
  last_camera: Option<(Vec3, Vec3)>,
  last_jumps: CameraJumps,
  /// Jumps of the last submitted frame, restored when a frame is abandoned, so the next frame still draws its cut.
  submitted_jumps: CameraJumps,
  /// Whether the camera cut this frame, as found by `next_motion`.
  is_camera_cut: bool,
  /// Pre-exposure of this frame and the last, by which each resolve rescales its history while the exposure adapts.
  pre_exposure: PreExposure,
}

impl Default for ResolveFeature {
  fn default() -> Self {
    Self {
      jitter: TemporalJitter::default(),
      offset: Vec2::ZERO,
      phases: 1,
      temporal: None,
      fsr_view: None,
      texture_bias: 0.0,
      resolve: None,
      upscaling: RenderUpscalingSettings::default(),
      is_light_linear: false,
      resolved: (1, 1),
      shown_size: None,
      is_upscaled: false,
      rescale: None,
      sharpening: SharpeningPlace::None,
      upscale: UpscaleUniform::default(),
      motion_previous: None,
      view_projection_previous: None,
      noise_frame: 0,
      prepared_at: None,
      frame_time: Duration::ZERO,
      refused: None,
      refused_rays: None,
      reference: None,
      last_camera: None,
      last_jumps: CameraJumps::default(),
      submitted_jumps: CameraJumps::default(),
      is_camera_cut: false,
      pre_exposure: PreExposure::NONE,
    }
  }
}

impl ResolveFeature {
  /// Name of the passes that resolve the frame: TAA, DLSS and DLSS ray reconstruction.
  pub(crate) const TEMPORAL: &str = "temporal";
  pub(crate) const DLSS: &str = "dlss";
  pub(crate) const RAY_RECONSTRUCTION: &str = "dlss ray reconstruction";
  /// Distance in metres, and cosine of the turn, in one frame beyond which the camera is taken to have cut: more than a
  /// sprint or fast flight at a low frame rate, and more than a third of a turn.
  const CUT_DISTANCE: f32 = 10.0;
  const CUT_TURN_COSINE: f32 = 0.5;

  /// Takes over the resolve of `last` with its history dropped, and the settings DLSS refused, so neither is made or
  /// tried again.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.resolve = last.resolve;
    self.refused = last.refused;
    self.refused_rays = last.refused_rays;

    if let Some(resolve) = &mut self.resolve {
      resolve.reset();
    }
  }

  /// Returns the next frame's sample offset within a pixel, in drawn pixels with `y` down, for a viewport `ratio` times
  /// the drawn size.
  ///
  /// It is jittered while the finished frame is resolved temporally or an FSR debug view is shown, and zero otherwise.
  /// `dlss` is `Some` on a GPU that has DLSS.
  pub(crate) fn next_jitter(&mut self, options: &RenderViewOptions, ratio: f32, dlss: Option<&Dlss>) -> Vec2 {
    let has_dlss: bool = dlss.is_some();
    let view: RenderDebugView = options.mode.debug_view;

    // A reference's sample is drawn unresolved at its own offset, with DLSS's unscaled mip bias, as a converged resolve
    // would look. The noise turns by sample, so the average of a still scene does not change over time.
    if let Some((sample, samples)) = self.reference {
      self.fsr_view = None;
      self.temporal = None;
      self.phases = samples;
      self.texture_bias = Self::get_bias(Some(RenderAntialiasing::Dlss), 1.0);
      self.offset = TemporalJitter::at(sample);
      self.noise_frame = sample;

      return self.offset;
    }

    self.fsr_view = view.is_fsr().then_some(view);
    self.temporal = if self.fsr_view.is_some() {
      Some(RenderAntialiasing::Fsr)
    } else {
      let antialiasing: RenderAntialiasing = options.features.antialiasing.get_available(has_dlss);

      (antialiasing.is_temporal() && view == RenderDebugView::Final).then_some(antialiasing)
    };
    self.phases = TemporalJitter::get_phases(ratio);
    self.texture_bias = Self::get_bias(self.temporal, ratio);
    self.offset = if self.temporal.is_some() {
      self.jitter.next(ratio)
    } else {
      Vec2::ZERO
    };

    self.offset
  }

  /// Returns the texture mip bias for a frame that `temporal` resolves to `ratio` times its size per side.
  pub(crate) fn get_bias(temporal: Option<RenderAntialiasing>, ratio: f32) -> f32 {
    let lost: f32 = -ratio.max(1.0).log2();

    match temporal {
      Some(RenderAntialiasing::Fsr | RenderAntialiasing::Dlss) => lost - 1.0,
      Some(_) => lost,
      None => 0.0,
    }
  }

  /// Returns this frame's texture mip bias, as decided by the last jitter.
  pub(crate) fn get_texture_bias(&self) -> f32 {
    self.texture_bias
  }

  /// Returns whether the camera moved or turned more than a camera can in one frame, and stores it for the next frame.
  ///
  /// It detects cuts for camera drivers that do not declare their jumps.
  pub(crate) fn is_cut(&mut self, view: &CameraView) -> bool {
    let forward: Vec3 = -view.view.row(2).truncate();
    let is_cut: bool = self.last_camera.is_some_and(|(position, last_forward)| {
      position.distance(view.position) > Self::CUT_DISTANCE || forward.dot(last_forward) < Self::CUT_TURN_COSINE
    });

    self.last_camera = Some((view.position, forward));
    is_cut
  }

  /// Returns whether the camera cut this frame, as found by `next_motion`.
  pub(crate) fn is_camera_cut(&self) -> bool {
    self.is_camera_cut
  }

  /// Draws the next frames unresolved as `sample` of `samples` of a reference; `None` resolves them again.
  pub(crate) fn set_reference(&mut self, reference: Option<(u32, u32)>) {
    self.reference = reference;
  }

  /// Returns the motion and reprojection of this frame, seen through `view` and drawn with the `jittered` view
  /// projection, and stores its cameras for the next.
  ///
  /// The first frame and any of the camera's `jumps` give no motion, so nothing streaks across a teleport. A cut,
  /// declared or detected by `is_cut` for a driver that does not declare them all, is kept for the prepare, which drops
  /// the histories; a snap keeps them.
  pub(crate) fn next_motion(&mut self, view: &CameraView, jittered: Mat4, jumps: CameraJumps) -> ViewMotion {
    let current: Mat4 = view.get_view_projection();
    let jump: Option<CameraJump> = jumps.find_since(&self.last_jumps);
    let is_guessed: bool = self.is_cut(view) && !jumps.is_complete;

    self.last_jumps = jumps;
    self.is_camera_cut = is_guessed || jump == Some(CameraJump::Cut);

    let still: ViewMotion = ViewMotion::still(view.view, current, jittered);
    let previous: Option<(Mat4, Mat4)> = self.motion_previous.replace((view.view, current));
    let jittered_previous: Option<Mat4> = self.view_projection_previous.replace(jittered);

    if self.is_camera_cut || jump.is_some() {
      return still;
    }

    let (view_previous, previous): (Mat4, Mat4) = previous.unwrap_or((view.view, current));

    ViewMotion {
      previous,
      jittered_previous: jittered_previous.unwrap_or(jittered),
      view_previous,
      ..still
    }
  }

  /// Returns the number of frames gathered by the temporal resolve, or the reference's sample, which rotates
  /// screen-space noise.
  #[cfg(test)]
  pub(crate) fn get_noise_frame(&self) -> u32 {
    self.noise_frame
  }

  /// Returns the reference sample this frame is drawn as, or `None` outside a reference.
  pub(crate) fn get_reference_sample(&self) -> Option<u32> {
    self.reference.map(|(sample, _)| sample)
  }

  /// Returns the temporal antialiasing in use, if any.
  pub(crate) fn get_temporal(&self) -> Option<RenderAntialiasing> {
    self.temporal
  }

  /// Writes the scene's render size as a share of the output into `applied`.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport) {
    applied.render_scale = self.upscaling.scale;
  }

  /// Returns the size the frame is resolved at.
  pub(crate) fn get_resolved(&self) -> (u32, u32) {
    self.resolved
  }

  /// Returns whether DLSS ray reconstruction resolves this frame.
  pub(crate) fn is_ray_reconstructed(&self) -> bool {
    matches!(self.resolve, Some(Resolve::RayReconstruction(_)))
  }

  /// Returns whether the shown frame is a separate one at the viewport's size.
  pub(crate) fn is_rescaled(&self) -> bool {
    self.shown_size.is_some()
  }

  /// Leaves this frame's sharpening to the present pass, when nothing is drawn over the resolved image.
  ///
  /// Call it once every unit knows what it draws.
  pub(crate) fn sharpen_in_present(&mut self) {
    if self.sharpening == SharpeningPlace::Pass {
      self.sharpening = SharpeningPlace::Present;
    }
  }

  /// Returns RCAS's sharpness for the present pass, or zero when it does not sharpen.
  pub(crate) fn get_present_sharpness(&self) -> f32 {
    match self.sharpening {
      SharpeningPlace::Present => self.upscale.sharpness,
      SharpeningPlace::None | SharpeningPlace::Pass => 0.0,
    }
  }

  /// Returns whether a frame of `render` texels writes the rescaled frame for a `viewport`: when it is rescaled
  /// (`rescale`), or when ray reconstruction resolves it at another size.
  ///
  /// Ray reconstruction draws nothing until its guides exist, and the rescale then takes the frame at the drawn size.
  pub(crate) fn is_upscale_written(
    rescale: Option<UpscaleStage>,
    is_ray_reconstructed: bool,
    render: (u32, u32),
    viewport: (u32, u32),
  ) -> bool {
    rescale.is_some() || (is_ray_reconstructed && render != viewport)
  }

  /// Returns the stage that rescales `source` texels to the `viewport`'s size, EASU up or the downsample down, or
  /// `None` for equal sizes.
  fn get_rescale(source: (u32, u32), viewport: (u32, u32)) -> Option<UpscaleStage> {
    (source != viewport).then_some(if source.0 < viewport.0 {
      UpscaleStage::Easu
    } else {
      UpscaleStage::Downsample
    })
  }

  /// Returns the size of the shown image, which is `drawn` unless it is rescaled.
  pub(crate) fn get_shown_size(&self, drawn: (u32, u32)) -> (u32, u32) {
    self.shown_size.unwrap_or(drawn)
  }
}

impl ViewFeature for ResolveFeature {
  /// Makes the history written this frame the one the next frame reads.
  fn end_frame(&mut self) {
    self.submitted_jumps = self.last_jumps;

    if let Some(resolve) = &mut self.resolve {
      resolve.swap();
    }
  }

  /// Drops the stored cameras and resets the resolve, so the next frame does not reproject from an unsubmitted frame.
  ///
  /// The jumps return to those of the last submitted frame, so a cut is drawn again.
  fn abandon_frame(&mut self) {
    self.last_jumps = self.submitted_jumps;
    self.motion_previous = None;
    self.view_projection_previous = None;

    if let Some(resolve) = &mut self.resolve {
      resolve.reset();
    }
  }

  /// Restarts the resolve for `restart`.
  ///
  /// Restarted motion drops the history, the jitter's phase, the last cameras and the noise's turn, so later frames
  /// depend only on those since. For a camera cut, which this unit finds itself, the prepare resets the history. A
  /// lighting cut resets the history here and keeps the cameras, since nothing moved.
  fn restart(&mut self, restart: ViewRestart) {
    match restart {
      ViewRestart::Motion => {
        self.resolve = None;
        self.jitter = TemporalJitter::default();
        self.motion_previous = None;
        self.view_projection_previous = None;
        self.prepared_at = None;
        self.noise_frame = 0;
        self.last_camera = None;
        self.is_camera_cut = false;
      }
      ViewRestart::Cut => {}
      ViewRestart::Light => {
        if let Some(resolve) = &mut self.resolve {
          resolve.reset();
        }
      }
    }
  }
}
