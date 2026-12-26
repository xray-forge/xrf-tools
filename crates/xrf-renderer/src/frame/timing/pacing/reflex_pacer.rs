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
}

impl ReflexPacer {
  /// Returns whether Reflex is pacing the frames.
  pub(crate) fn is_pacing(&self) -> bool {
    self.mode.is_some()
  }

  /// Sets the pacing `mode` on `device` from this frame on, or stops pacing with `None`.
  ///
  /// Stopping also resets the driver's sleep mode, so its frame limit does not persist.
  pub(crate) fn drive(&mut self, device: &wgpu::Device, mode: Option<ReflexSleepMode>) {
    if mode == self.mode {
      return;
    }

    let Some(mode) = mode else {
      let stopped: Result<(), String> = self
        .reflex
        .as_ref()
        .map_or(Ok(()), |reflex| reflex.set_sleep_mode(ReflexSleepMode::default()));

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
      .and_then(|reflex| reflex.set_sleep_mode(mode).map(|()| reflex));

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
  pub(crate) fn sleep(&mut self, frame: u64) {
    let Some(reflex) = self.reflex.as_ref().filter(|_| self.is_pacing()) else {
      return;
    };
    let slept: Result<(), String> = reflex
      .sleep()
      .and_then(|()| reflex.set_marker(frame, ReflexMarker::SimulationStart));

    self.check(slept);
  }

  /// Marks that frame `frame` reached `marker`; does nothing while Reflex is not pacing.
  pub(crate) fn mark(&mut self, frame: u64, marker: ReflexMarker) {
    let Some(reflex) = self.reflex.as_ref().filter(|_| self.is_pacing()) else {
      return;
    };
    let marked: Result<(), String> = reflex.set_marker(frame, marker);

    self.check(marked);
  }

  /// Returns the driver's latency report of recent frames while Reflex is pacing.
  pub(crate) fn read_latency(&self) -> Option<ReflexLatencyReport> {
    self.reflex.as_ref().filter(|_| self.is_pacing())?.get_latency()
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
