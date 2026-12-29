use xrf_reflex::{Reflex, ReflexLatencyReport, ReflexMarker, ReflexSleepMode};

/// NVIDIA Reflex pacing of a GPU's frames, started the first time a low-latency window asks for it.
///
/// If it cannot start or a call fails, it logs the reason once and stays off for the GPU's lifetime, and the renderer
/// paces the frames itself.
#[derive(Default)]
pub(crate) struct ReflexPacer {
  reflex: Option<Reflex>,
  /// Whether Reflex was found unavailable on this GPU.
  is_refused: bool,
  /// Current sleep mode; `None` while Reflex is not pacing.
  mode: Option<ReflexSleepMode>,
  /// Whether the window's swapchain was replaced since the mode was set, so that the new one may lack it.
  is_swapchain_new: bool,
}

impl ReflexPacer {
  /// Returns whether Reflex is pacing the frames.
  pub(crate) fn is_pacing(&self) -> bool {
    self.mode.is_some()
  }

  /// Notes that the low-latency window has a new swapchain, on which the next `drive` sets the mode again.
  pub(crate) fn note_new_swapchain(&mut self) {
    self.is_swapchain_new = true;
  }

  /// Sets the pacing `mode` on `device` from this frame on, or stops pacing with `None`. `surface` is the low-latency
  /// window's, here and in the calls below.
  ///
  /// Stopping also resets the driver's sleep mode, so its frame limit does not persist.
  pub(crate) fn drive(
    &mut self,
    device: &wgpu::Device,
    surface: Option<&wgpu::Surface<'_>>,
    mode: Option<ReflexSleepMode>,
  ) {
    let is_swapchain_new: bool = std::mem::take(&mut self.is_swapchain_new);

    if mode == self.mode && (mode.is_none() || !is_swapchain_new) {
      return;
    }

    let Some(mode) = mode else {
      let stopped: Result<(), String> = self.reflex.as_mut().map_or(Ok(()), |reflex| {
        reflex.set_sleep_mode(surface, ReflexSleepMode::default())
      });

      self.mode = None;
      self.check(stopped);

      return;
    };

    if self.is_refused {
      return;
    }

    // Reflex also starts on another vendor's GPU when NVIDIA's driver is installed, and then refuses its first mode.
    let is_starting: bool = self.reflex.is_none();
    let set: Result<Reflex, String> = self
      .reflex
      .take()
      .map_or_else(|| Reflex::start(device), Ok)
      .and_then(|mut reflex| reflex.set_sleep_mode(surface, mode).map(|()| reflex));

    match set {
      Ok(reflex) => {
        if is_starting {
          log::info!("NVIDIA Reflex paces the frames");
        }

        self.reflex = Some(reflex);
        self.mode = Some(mode);
      }
      Err(reason) => self.refuse(reason),
    }
  }

  /// Sleeps until the driver wants frame `frame` to start and marks its start; does nothing while Reflex is not pacing.
  pub(crate) fn sleep(&mut self, surface: Option<&wgpu::Surface<'_>>, frame: u64) {
    let Some(reflex) = self.reflex.as_mut().filter(|_| self.mode.is_some()) else {
      return;
    };
    let slept: Result<(), String> = reflex
      .sleep(surface)
      .and_then(|()| reflex.set_marker(surface, frame, ReflexMarker::SimulationStart));

    self.check(slept);
  }

  /// Marks that frame `frame` reached `marker`; does nothing while Reflex is not pacing.
  pub(crate) fn mark(&mut self, surface: Option<&wgpu::Surface<'_>>, frame: u64, marker: ReflexMarker) {
    let Some(reflex) = self.reflex.as_mut().filter(|_| self.mode.is_some()) else {
      return;
    };
    let marked: Result<(), String> = reflex.set_marker(surface, frame, marker);

    self.check(marked);
  }

  /// Returns the driver's latency report of recent frames while Reflex is pacing.
  pub(crate) fn read_latency(&self, surface: Option<&wgpu::Surface<'_>>) -> Option<ReflexLatencyReport> {
    self.reflex.as_ref().filter(|_| self.is_pacing())?.get_latency(surface)
  }

  /// Disables Reflex for good on this GPU when `result` is an error.
  fn check(&mut self, result: Result<(), String>) {
    if let Err(reason) = result {
      self.refuse(reason);
    }
  }

  /// Logs why Reflex is unavailable and disables it.
  fn refuse(&mut self, reason: String) {
    log::warn!("NVIDIA Reflex is unavailable: {reason}; the renderer paces the frames itself");
    self.reflex = None;
    self.mode = None;
    self.is_refused = true;
  }
}
