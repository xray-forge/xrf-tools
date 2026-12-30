use std::time::{Duration, Instant};

use xrf_dlss::{Dlss, DlssRaySettings, DlssRenderRange, DlssUpscalerSettings};
use xrf_math::glam::{Mat4, Vec2};
use xrf_renderer_contract::{CameraView, RenderAntialiasing, RenderUpscalingSettings};

use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::image::resolve::dlss::dlss_modes::DlssModes;
use crate::feature::image::resolve::dlss::dlss_resolve::DlssResolve;
use crate::feature::image::resolve::dlss::ngx_evaluation::NgxEvaluation;
use crate::feature::image::resolve::dlss::ray_reconstruction_resolve::RayReconstructionResolve;
use crate::feature::image::resolve::fsr::fsr_dispatch::FsrDispatch;
use crate::feature::image::resolve::fsr::fsr_resolve::FsrResolve;
use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
use crate::feature::image::resolve::fsr::targets::fsr_targets::FsrTargets;
use crate::feature::image::resolve::resolve::Resolve;
use crate::feature::image::resolve::resolve_decisions::ResolveDecisions;
use crate::feature::image::resolve::resolve_feature::ResolveFeature;
use crate::feature::image::resolve::resolve_sizes::ResolveSizes;
use crate::feature::image::resolve::temporal::temporal_frame::TemporalFrame;
use crate::feature::image::resolve::temporal::temporal_pass::TemporalPass;
use crate::feature::image::resolve::temporal::temporal_resolve::TemporalResolve;
use crate::feature::image::resolve::temporal::temporal_uniform::TemporalUniform;
use crate::feature::image::resolve::upscale::sharpening_place::SharpeningPlace;
use crate::feature::image::resolve::upscale::upscale_uniform::UpscaleUniform;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::history::History;
use crate::frame::targets::view_targets::ViewTargets;

impl ResolveFeature {
  /// Prepares this frame's resolve for targets of `render` texels, `None` before they exist, and returns the values
  /// other units read.
  ///
  /// DLSS ray reconstruction is used when requested, supported by the GPU, and the scene holds linear light; otherwise
  /// DLSS only upscales. The light is written at `pre_exposure`, by which each resolve rescales its history.
  pub(crate) fn prepare(
    &mut self,
    frame: &ViewPrepare<'_>,
    now: Instant,
    render: Option<(u32, u32)>,
    pre_exposure: PreExposure,
  ) -> ResolveDecisions {
    let &ViewPrepare {
      device,
      dlss,
      view,
      resolved,
      output,
      options,
      ..
    } = frame;
    let upscaling: RenderUpscalingSettings = options.output.upscaling;
    let is_linear: bool = options.is_scene_linear();
    let is_light_linear: bool = options.is_light_linear();

    self.upscaling = upscaling;
    self.is_light_linear = is_light_linear;
    self.pre_exposure = pre_exposure;

    self.frame_time = self
      .prepared_at
      .map_or(Duration::ZERO, |before| now.duration_since(before));
    self.prepared_at = Some(now);

    // Resolved frames turn the screen-space noise; a reference's sample already set it (`next_jitter`).
    if self.temporal.is_some() && self.reference.is_none() {
      self.noise_frame = self.noise_frame.wrapping_add(1);
    }

    let display: (u32, u32) = (resolved.0.max(1), resolved.1.max(1));
    let viewport: (u32, u32) = (output.width.max(1), output.height.max(1));

    self.resolved = display;

    if std::mem::take(&mut self.is_camera_cut)
      && let Some(resolve) = &mut self.resolve
    {
      resolve.reset();
    }

    match (render, self.temporal) {
      (Some(render), Some(RenderAntialiasing::Fsr)) => {
        self.prepare_fsr(frame, ResolveSizes { render, display });
      }
      (Some(render), Some(RenderAntialiasing::Dlss)) => {
        let is_reconstructing: bool =
          upscaling.is_ray_reconstructed && is_linear && dlss.is_some_and(Dlss::has_ray_reconstruction);

        if !(is_reconstructing && self.prepare_ray_reconstruction(frame, ResolveSizes { render, display }))
          && !self.prepare_dlss(frame, ResolveSizes { render, display })
        {
          self.temporal = Some(RenderAntialiasing::Fsr);
          self.prepare_fsr(frame, ResolveSizes { render, display });
        }
      }
      (Some(render), Some(_)) => self.prepare_temporal(device, view, ResolveSizes { render, display }),
      _ => self.resolve = None,
    }

    let Some(render) = render else {
      return self.get_decisions();
    };
    // Input of the viewport's rescale: the temporal resolve's output, or the drawn frame.
    let source: (u32, u32) = if self.resolve.is_some() { display } else { render };

    self.rescale = Self::get_rescale(source, viewport);
    // Sharpened when upscaled, or when a temporal resolve gathers frames at the viewport's size, since its filtering
    // softens motion like an upscale. FSR's debug views are never sharpened, so they show exact values.
    let is_sharpened: bool =
      upscaling.sharpening > 0.0 && (render.0 < viewport.0 || self.resolve.is_some()) && self.fsr_view.is_none();

    self.sharpening = if is_sharpened {
      SharpeningPlace::Pass
    } else {
      SharpeningPlace::None
    };
    self.shown_size = (render != viewport || self.rescale.is_some() || is_sharpened).then_some(viewport);
    self.is_upscaled = Self::is_upscale_written(self.rescale, self.is_ray_reconstructed(), render, viewport);

    self.upscale = UpscaleUniform {
      output_size: Vec2::new(viewport.0 as f32, viewport.1 as f32),
      sharpness: upscaling.get_sharpness(),
      linear: f32::from(u8::from(is_linear)),
    };

    self.get_decisions()
  }

  fn get_decisions(&self) -> ResolveDecisions {
    ResolveDecisions {
      noise_frame: self.noise_frame,
      reference_sample: self.get_reference_sample(),
      is_temporal: self.temporal.is_some(),
      is_ray_reconstructed: self.is_ray_reconstructed(),
    }
  }

  /// Prepares TAA's history at the output's size, kept while it fits, and its uniform: this and the last view
  /// projection, and the jitter.
  fn prepare_temporal(
    &mut self,
    device: &wgpu::Device,
    view: &CameraView,
    ResolveSizes { render, display }: ResolveSizes,
  ) {
    let is_fitting: bool = matches!(
      &self.resolve,
      Some(Resolve::Temporal(temporal))
        if temporal.render == render && temporal.history.get_written().get_size() == display
    );

    if !is_fitting {
      self.resolve = Some(Resolve::Temporal(Box::new(TemporalResolve {
        history: History::new(|side| {
          FrameTexture::new(
            device,
            ["temporal history 0", "temporal history 1"][side],
            display,
            TemporalPass::HISTORY,
            wgpu::TextureUsages::COPY_SRC,
          )
        }),
        flicker: History::new(|side| {
          FrameTexture::new(
            device,
            ["temporal flicker 0", "temporal flicker 1"][side],
            display,
            TemporalPass::FLICKER,
            wgpu::TextureUsages::empty(),
          )
        }),
        render,
        previous: None,
        uniform: TemporalUniform::default(),
      })));
    }

    let Some(Resolve::Temporal(temporal)) = &mut self.resolve else {
      return;
    };
    let TemporalResolve {
      history,
      previous,
      uniform,
      ..
    } = &mut **temporal;
    let current: Mat4 = view.get_view_projection();
    let (last, last_view): (Mat4, Mat4) = previous.unwrap_or((current, view.view));

    *uniform = TemporalUniform::new(TemporalFrame {
      current,
      previous: last,
      previous_view: last_view,
      jitter: self.offset,
      is_history_valid: history.is_valid() && previous.is_some(),
      history_scale: self.pre_exposure.get_history_scale(),
    });
    *previous = Some((current, view.view));
  }

  /// Prepares FSR's targets, kept while they fit, and its constants, for linear light when the scene holds it.
  fn prepare_fsr(
    &mut self,
    &ViewPrepare {
      device,
      view,
      options,
      first_person,
      ..
    }: &ViewPrepare<'_>,
    ResolveSizes { render, display }: ResolveSizes,
  ) {
    let is_hdr: bool = options.is_scene_linear();

    if !matches!(&self.resolve, Some(Resolve::Fsr(fsr)) if fsr.targets.is_sized(render, display)) {
      self.resolve = Some(Resolve::Fsr(Box::new(FsrResolve {
        targets: FsrTargets::new(device, render, display, ViewTargets::SCENE),
        uniform: FsrUniform::default(),
        previous_view: None,
      })));
    }

    let Some(Resolve::Fsr(fsr)) = &mut self.resolve else {
      return;
    };
    let FsrResolve {
      targets,
      uniform,
      previous_view,
    } = &mut **fsr;

    // Last frame's jitter, converted back from FSR's sign; unused on a fresh frame.
    let previous_offset: Vec2 = -uniform.jitter;

    *uniform = FsrUniform::new(
      FsrDispatch {
        render,
        display,
        jitter: self.offset,
        previous_jitter: previous_offset,
        phases: self.phases,
        frame_index: targets.frames.get_frame(),
        previous_view: previous_view.replace(view.view).unwrap_or(view.view),
        first_person,
        is_hdr,
      },
      view,
    )
    .with_delta_pre_exposure(self.pre_exposure.get_history_scale());
  }

  /// Prepares the DLSS upscaler from `render` to `display` size, kept while it fits, for linear light when the scene
  /// holds it.
  ///
  /// Returns whether DLSS resolves this frame; FSR does when DLSS refuses the settings.
  fn prepare_dlss(
    &mut self,
    &ViewPrepare {
      device,
      queue,
      dlss,
      options,
      ..
    }: &ViewPrepare<'_>,
    ResolveSizes { render, display }: ResolveSizes,
  ) -> bool {
    let modes: DlssModes = DlssModes {
      upscaling: self.upscaling,
      is_light_linear: self.is_light_linear,
    };
    let settings: DlssUpscalerSettings = DlssUpscalerSettings {
      output: display,
      quality: modes.get_quality(),
      preset: modes.get_preset(),
      is_hdr: options.is_scene_linear(),
    };

    // Once NGX refuses an evaluation at run time, it refuses every later one.
    if let Some(Resolve::Dlss(resolve)) = &mut self.resolve
      && let Some(error) = resolve.evaluation.take_refusal()
    {
      log::warn!("FSR resolves in DLSS's place: {error}");
      self.resolve = None;
      self.refused = Some(settings);
    }

    if self.refused == Some(settings) {
      return false;
    }

    let Some(dlss) = dlss else {
      return false;
    };

    if !matches!(&self.resolve, Some(Resolve::Dlss(resolve)) if resolve.upscaler.is_fitting(settings)) {
      // The old one is dropped first; NGX releases it once the device has finished with it.
      self.resolve = None;

      xrf_profiler::scope!("create DLSS feature");

      match dlss.create_upscaler(settings) {
        Ok(upscaler) => {
          self.resolve = Some(Resolve::Dlss(Box::new(DlssResolve {
            upscaler,
            output: DlssResolve::create_output(device, queue, "dlss output", display),
            is_reset: true,
            evaluation: NgxEvaluation::default(),
          })));
        }
        Err(error) => {
          log::warn!("FSR resolves in DLSS's place: {error}");
          self.refused = Some(settings);

          return false;
        }
      }
    }

    let Some(Resolve::Dlss(resolve)) = &self.resolve else {
      return false;
    };
    let range: DlssRenderRange = resolve.upscaler.get_render_range();

    if !range.contains(render) {
      log::warn!(
        "FSR resolves in DLSS's place: DLSS upscales from {:?} to {:?} into {display:?}, not from {render:?}",
        range.min,
        range.max
      );
      self.refused = Some(settings);

      return false;
    }

    true
  }

  /// Prepares DLSS ray reconstruction from `render` to `display` size, kept while it fits, with this frame's unjittered
  /// view and projection.
  ///
  /// Returns whether ray reconstruction resolves this frame; super resolution does when it refuses the settings.
  fn prepare_ray_reconstruction(
    &mut self,
    &ViewPrepare {
      device,
      queue,
      dlss,
      view,
      ..
    }: &ViewPrepare<'_>,
    ResolveSizes { render, display }: ResolveSizes,
  ) -> bool {
    let modes: DlssModes = DlssModes {
      upscaling: self.upscaling,
      is_light_linear: self.is_light_linear,
    };
    let settings: DlssRaySettings = DlssRaySettings {
      output: display,
      quality: modes.get_quality(),
      preset: modes.get_ray_preset(),
    };

    // Once NGX refuses an evaluation at run time, it refuses every later one.
    if let Some(Resolve::RayReconstruction(resolve)) = &mut self.resolve
      && let Some(error) = resolve.evaluation.take_refusal()
    {
      log::warn!("DLSS upscales without reconstructing rays: {error}");
      self.resolve = None;
      self.refused_rays = Some(settings);
    }

    if self.refused_rays == Some(settings) {
      return false;
    }

    let Some(dlss) = dlss else {
      return false;
    };
    let is_fitting: bool = matches!(
      &self.resolve,
      Some(Resolve::RayReconstruction(resolve)) if resolve.reconstructor.is_fitting(settings)
    );

    if !is_fitting {
      // The old one is dropped first; NGX releases it once the device has finished with it.
      self.resolve = None;

      xrf_profiler::scope!("create DLSS feature");

      match dlss.create_ray_reconstructor(settings) {
        Ok(reconstructor) => {
          self.resolve = Some(Resolve::RayReconstruction(Box::new(RayReconstructionResolve {
            reconstructor,
            output: DlssResolve::create_output(device, queue, "ray reconstruction output", display),
            is_reset: true,
            view: Mat4::IDENTITY,
            projection: Mat4::IDENTITY,
            evaluation: NgxEvaluation::default(),
          })));
        }
        Err(error) => {
          log::warn!("DLSS upscales without reconstructing rays: {error}");
          self.refused_rays = Some(settings);

          return false;
        }
      }
    }

    let Some(Resolve::RayReconstruction(resolve)) = &mut self.resolve else {
      return false;
    };
    let range: DlssRenderRange = resolve.reconstructor.get_render_range();

    if !range.contains(render) {
      log::warn!(
        "DLSS upscales without reconstructing rays: it reconstructs from {:?} to {:?} into {display:?}, not from {render:?}",
        range.min,
        range.max
      );
      self.refused_rays = Some(settings);

      return false;
    }

    (resolve.view, resolve.projection) = Self::get_ray_camera(view);

    true
  }

  /// Returns the view and projection by which DLSS ray reconstruction places hits, unjittered since NGX takes the
  /// jitter separately.
  pub(crate) fn get_ray_camera(view: &CameraView) -> (Mat4, Mat4) {
    (view.view, view.projection)
  }
}
