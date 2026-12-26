use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderExposureSettings, RenderLightLevel, RenderViewOptions};
use xrf_renderer_core::{GraphBuffer, GraphBufferAccess, GraphDeclaration, StorageArrayMut, StorageValueMut};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::adaptation::exposure_metering::ExposureMetering;
use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::image::exposure::exposure_buffer::ExposureBuffer;
use crate::feature::image::exposure::exposure_parameters::ExposureParameters;
use crate::feature::image::exposure::exposure_step::ExposureStep;
use crate::feature::image::exposure::exposure_uniform::ExposureUniform;
use crate::feature::image::exposure::histogram::exposure_histogram_parameters::ExposureHistogramParameters;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::readback::value_readback::ValueReadback;
use crate::frame::targets::view_target_handles::ViewTargetHandles;

/// Longest frame time the adaptation uses, so a stall does not snap it to one frame's measurement.
const LONGEST_STEP: Duration = Duration::from_millis(250);
/// Time the physical law still holds after a strike's last lit frame, so its fading light or a second strike does not
/// move the scale.
const STRIKE_TAIL: Duration = Duration::from_millis(250);

/// Exposure of one viewport: the tonemap scale, adapted on the GPU from luminance cells, with a rate the CPU advances.
///
/// Under linear lighting a histogram of the scene's light replaces the cells; at the authored levels it also reads the
/// frame as the engine's cells do. The scale is fixed when it does not adapt, and is read back for the next frames to
/// write their light at.
pub(crate) struct ExposureFeature {
  /// Adapted scale, then each cell's luminance.
  pub state: wgpu::Buffer,
  /// Histogram of linear lighting, cleared each time the scale settles.
  bins: wgpu::Buffer,
  /// Adaptation of this frame.
  pub params: ExposureUniform,
  /// Metering of linear lighting this frame.
  histogram: ExposureHistogramUniform,
  /// Share by which this frame moves the scale, `f_luminance_adapt`.
  rate: f32,
  last: Option<Instant>,
  /// Whether the passes read the state's scale rather than one.
  is_adapting: bool,
  /// Whether this frame is metered and moves the scale.
  is_measuring: bool,
  /// Whether the lighting is linear and metered by the histogram.
  is_linear: bool,
  /// Last written scale held by linear lighting while it does not adapt.
  held: Option<f32>,
  /// Asynchronous readback of the state, whose scale the next frames of linear lighting are written at.
  readback: ValueReadback<ExposureState>,
  /// Whether the pending readback was made before the colour space changed and must be dropped.
  is_readback_stale: bool,
  /// Scale at which this frame's light is written, and the last frame's.
  pre_exposure: PreExposure,
  /// Last metering of linear lighting, or a daylit exterior's key without a bright end and land level while the scale
  /// is held or starts.
  metering: ExposureMetering,
  /// Whether the scale is frozen without metering, as for a capture whose tiles must share one exposure to hide their
  /// seams.
  is_frozen: bool,
  /// Whether the next metered frame takes its measurement at once, after a restart.
  is_restarted: bool,
  /// Time a lightning strike last lit a frame.
  struck_at: Option<Instant>,
}

impl ExposureFeature {
  /// Cells per side over which luminance is measured, as in `rt_LUM_64`.
  pub(crate) const CELLS: u32 = 64;
  /// Initial adaptation rate, also set by a restart or a change of colour space.
  const START_RATE: f32 = 0.5;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    let state: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("exposure"),
      size: size_of::<ExposureBuffer>() as u64,
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
      mapped_at_creation: false,
    });
    let bins: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("exposure histogram"),
      size: u64::from(ExposureHistogramUniform::BINS + ExposureHistogramUniform::ENGINE_SLOTS)
        * size_of::<u32>() as u64,
      usage: wgpu::BufferUsages::STORAGE,
      mapped_at_creation: false,
    });
    let exposure: Self = Self {
      state,
      bins,
      params: ExposureUniform::default(),
      histogram: ExposureHistogramUniform::default(),
      rate: Self::START_RATE,
      last: None,
      is_adapting: false,
      is_measuring: false,
      is_linear: false,
      held: None,
      readback: ValueReadback::new(device, "exposure readback"),
      is_readback_stale: false,
      pre_exposure: PreExposure::NONE,
      metering: ExposureMetering::default(),
      is_frozen: false,
      is_restarted: false,
      struck_at: None,
    };

    exposure.reset(queue, 1.0);

    exposure
  }

  /// Prepares this frame's exposure and returns the values that other units read.
  ///
  /// Adaptation advances by the time since the last frame. When it is off, the scale is one, or the level's held scale
  /// under linear lighting (`ExposureHistogramUniform::get_held_scale`). A change of colour space restarts it and drops
  /// earlier metering. While lightning lights the frame (`is_striking`) and for `STRIKE_TAIL` after, the physical
  /// levels hold their scale.
  pub(crate) fn prepare(
    &mut self,
    queue: &wgpu::Queue,
    options: &RenderViewOptions,
    is_striking: bool,
    now: Instant,
  ) -> ExposureDecisions {
    if is_striking {
      self.struck_at = Some(now);
    }

    self.advance(queue, options, now);

    ExposureDecisions {
      is_adapting: self.is_adapting,
      pre_exposure: self.pre_exposure,
      metering: self.metering,
    }
  }

  fn advance(&mut self, queue: &wgpu::Queue, options: &RenderViewOptions, now: Instant) {
    let settings: &RenderExposureSettings = &options.features.exposure;
    let is_linear: bool = options.is_light_linear();
    let is_switched: bool = is_linear != self.is_linear;
    let read: Option<ExposureState> = self.take_readback();
    let scale: Option<f32> = read
      .map(|state| state.adapted)
      .filter(|adapted| adapted.is_finite() && *adapted > 0.0);

    if self.is_frozen && !is_switched {
      // A frozen scale stays in the state, and light is written at the last frame's.
      self.is_measuring = false;
      self.pre_exposure.previous = self.pre_exposure.current;

      return;
    }

    if is_switched {
      // Linear lighting starts at its held scale: the engine's at the authored levels, a daylit exterior's at the
      // physical ones. A pending readback holds the other model's scale and is dropped.
      let start: f32 = if is_linear {
        ExposureHistogramUniform::get_held_scale(options.features.light_level, settings.compensation)
      } else {
        1.0
      };

      self.is_linear = is_linear;
      self.is_readback_stale = !self.readback.is_free();
      self.last = None;
      self.rate = Self::START_RATE;
      self.held = None;
      self.reset(queue, start);
      self.pre_exposure = PreExposure {
        current: start,
        previous: start,
      };
      self.metering = ExposureMetering {
        key: ExposureHistogramUniform::get_daylit_key(start),
        ..ExposureMetering::default()
      };
    }

    if is_linear {
      let previous: f32 = self.pre_exposure.current;

      self.prepare_physical(queue, settings, options.features.light_level, now);
      self.pre_exposure = PreExposure {
        current: self.held.or(scale).unwrap_or(self.pre_exposure.current),
        previous,
      };

      self.metering = match (self.held, read) {
        (Some(held), _) => ExposureMetering {
          key: ExposureHistogramUniform::get_daylit_key(held),
          ..ExposureMetering::default()
        },
        (None, Some(state)) => ExposureMetering {
          key: Some(state.key.exp2())
            .filter(|key| key.is_finite() && *key > 0.0)
            .unwrap_or(self.metering.key),
          bright: Some(state.bright.exp2())
            .filter(|bright| bright.is_finite() && *bright > 0.0)
            .or(self.metering.bright),
          land: Some(state.key - state.adapted.log2())
            .filter(|land| land.is_finite())
            .or(self.metering.land),
        },
        (None, None) => self.metering,
      };

      return;
    }

    self.pre_exposure = PreExposure::NONE;
    self.metering = ExposureMetering::default();

    if !settings.is_enabled {
      if self.is_adapting {
        self.is_adapting = false;
        self.last = None;
        self.rate = Self::START_RATE;
        self.reset(queue, 1.0);
      }

      self.is_measuring = false;

      return;
    }

    let delta: Duration = self.get_delta(now);

    self.is_adapting = true;
    self.is_measuring = true;
    self.last = Some(now);
    self.params = if std::mem::take(&mut self.is_restarted) {
      ExposureUniform::new_whole(settings)
    } else {
      ExposureUniform::new(settings, self.advance_rate(delta, settings))
    };
  }

  /// Advances the rate by `delta`, `f_luminance_adapt = .9 * f + .1 * dt * adaptation`, and returns the share by which
  /// this frame moves the scale.
  ///
  /// The share is limited to one, since a larger one would overshoot and make the scale oscillate on slow frames.
  fn advance_rate(&mut self, delta: Duration, settings: &RenderExposureSettings) -> f32 {
    self.rate = 0.9 * self.rate + 0.1 * delta.as_secs_f32() * settings.adaptation;

    self.rate.min(1.0)
  }

  /// Prepares the metering of linear lighting: the histogram and the engine's rate, which the authored levels use, or
  /// the held scale (`ExposureHistogramUniform::get_held_scale`) when exposure is off.
  ///
  /// The first frame goes straight to its target.
  fn prepare_physical(
    &mut self,
    queue: &wgpu::Queue,
    settings: &RenderExposureSettings,
    level: RenderLightLevel,
    now: Instant,
  ) {
    self.is_adapting = true;

    if !settings.is_enabled {
      let held: f32 = ExposureHistogramUniform::get_held_scale(level, settings.compensation);

      self.is_measuring = false;
      self.last = None;

      if self.held != Some(held) {
        self.held = Some(held);
        self.reset(queue, held);
      }

      return;
    }

    let delta: Duration = self.get_delta(now);
    let engine_blend: f32 = self.advance_rate(delta, settings);
    let is_restarted: bool = std::mem::take(&mut self.is_restarted);

    self.histogram = ExposureHistogramUniform::new(
      settings,
      level,
      ExposureStep {
        delta: delta.as_secs_f32(),
        engine_blend,
        is_snapped: self.last.is_none() || is_restarted,
        is_held: self
          .struck_at
          .is_some_and(|struck| now.saturating_duration_since(struck) <= STRIKE_TAIL),
      },
    );
    self.is_measuring = true;
    self.last = Some(now);
    self.held = None;
  }

  /// Returns the metering of linear lighting this frame.
  #[cfg(test)]
  pub(crate) fn get_histogram(&self) -> &ExposureHistogramUniform {
    &self.histogram
  }

  /// Freezes the scale, or lets it adapt again.
  pub(crate) fn set_frozen(&mut self, is_frozen: bool) {
    self.is_frozen = is_frozen;
    self.last = None;
  }

  /// Returns the time the adaptation advances by: the time since the last frame, at most `LONGEST_STEP`, or zero on the
  /// first.
  fn get_delta(&self, now: Instant) -> Duration {
    self.last.map_or(Duration::ZERO, |last| (now - last).min(LONGEST_STEP))
  }

  /// Takes the state read back since the last frame, or `None` for one copied before the colour space changed.
  ///
  /// The light is correct at any scale, since the passes divide it out (`frame_scale`); the latest one keeps it near
  /// the displayed range.
  fn take_readback(&mut self) -> Option<ExposureState> {
    let state: XrfResult<ExposureState> = self.readback.take()?;

    if std::mem::take(&mut self.is_readback_stale) {
      return None;
    }

    state.ok()
  }

  /// Adds the passes that measure the frame and move the shared scale, or nothing while it does not measure.
  ///
  /// The engine's exposure measures the high target. Linear lighting counts the scene into the histogram, and at the
  /// authored levels reads it as the engine's meter does, through the frame's lighting.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes, handles, lit, ..
    }: ViewRecord<'a>,
  ) {
    let ViewTargetHandles {
      high,
      scene,
      depth: depth_target,
      size,
      ..
    } = handles;
    if !self.is_measuring {
      return;
    }

    let state: GraphBuffer = lit.exposure;

    if self.is_linear {
      let bins: GraphBuffer = bindings.import_buffer(&mut *graph, "exposure histogram", &self.bins);
      let parameters: ExposureHistogramParameters = ExposureHistogramParameters {
        scene,
        depth_target,
        state: StorageValueMut::new(state),
        bins: StorageArrayMut::new(bins),
        params: runtime.push_uniform(&self.histogram),
        lighting: lit.lighting,
      };

      // The meter averages the whole frame into one exposure.
      graph
        .add_compute_pass("exposure histogram")
        .tag(JitterGuard::READS_DEPTH)
        .tag(JitterGuard::READS_SCENE)
        .parameters(&parameters)
        .record(move |context| passes.image.exposure.record_histogram(context, &parameters, size));
      graph
        .add_encoder_pass("exposure readback")
        .buffer(state, GraphBufferAccess::CopySource)
        .keep()
        .record(move |context| {
          let source: &wgpu::Buffer = context.get_buffer(state);

          self.record_readback(context.get_encoder(), source);
        });

      return;
    }

    let parameters: ExposureParameters = ExposureParameters {
      high,
      state: StorageValueMut::new(state),
      params: runtime.push_uniform(&self.params),
    };

    // The meter averages the whole frame into one exposure.
    graph
      .add_compute_pass("exposure")
      .tag(JitterGuard::READS_HIGH)
      .parameters(&parameters)
      .record(move |context| passes.image.exposure.record(context, &parameters));
  }

  /// Records a copy of the exposure's state from `source` into the readback, unless one is still pending.
  pub(crate) fn record_readback(&self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Buffer) {
    self.readback.record(encoder, source, 0);
  }

  /// Writes `scale` as both the state's scale and the last frame's.
  fn reset(&self, queue: &wgpu::Queue, scale: f32) {
    let state: ExposureBuffer = ExposureBuffer {
      adapted: scale,
      used: scale,
      key: ExposureHistogramUniform::get_daylit_key(scale).log2(),
      bright: f32::NAN,
      ..bytemuck::Zeroable::zeroed()
    };

    queue.write_buffer(&self.state, 0, bytemuck::bytes_of(&state));
  }
}

impl ViewFeature for ExposureFeature {
  /// Requests the readback of the state this frame copied.
  fn end_frame(&mut self) {
    self.readback.request();
  }

  /// Drops the state this frame copied.
  fn abandon_frame(&mut self) {
    self.readback.abandon();
  }

  /// Restarts the adaptation: the next metered frame takes its measurement at once, as a first frame does, and the rate
  /// is reset.
  ///
  /// Later frames then depend only on those since the restart, and a cut never shows the previous place's exposure. A
  /// frozen scale is held and does the same once it adapts again.
  fn restart(&mut self, _: ViewRestart) {
    self.last = None;
    self.rate = Self::START_RATE;
    self.is_restarted = true;
  }
}
