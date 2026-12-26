use xrf_reflex::{Reflex, ReflexLatencyReport, ReflexMarker, ReflexSleepMode};

/// NVIDIA Reflex pacing one GPU's frames while a low-latency window asks for it: started on that GPU the first time it
/// is asked, its sleep mode set only as it changes, the sleep and markers of each frame, and the driver's latency
/// report. Where it cannot start or a call fails, it says why in one log line and stays off for the GPU's life, the
/// frames paced as without it.
#[derive(Default)]
pub(crate) struct ReflexPacer {
  reflex: Option<Reflex>,
  /// Whether Reflex was found unavailable on this GPU.
  is_refused: bool,
  /// The sleep mode last set, none while Reflex does not pace the frames.
  mode: Option<ReflexSleepMode>,
}

impl ReflexPacer {
  /// Whether Reflex paces the frames now.
  pub(crate) fn is_pacing(&self) -> bool {
    self.mode.is_some()
  }

  /// Paces the frames from this one on as `mode` asks, none to stop, on `device`. A stop sets the driver's sleep mode
  /// off, so no limit of its own outlives it.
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

    // A device of another vendor's GPU starts wherever NVIDIA's driver is installed too, and refuses its first mode.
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

  /// Sleeps where the driver times frame `frame` to start, and marks its start; nothing while Reflex does not pace.
  pub(crate) fn sleep(&mut self, frame: u64) {
    let Some(reflex) = self.reflex.as_ref().filter(|_| self.is_pacing()) else {
      return;
    };
    let slept: Result<(), String> = reflex
      .sleep()
      .and_then(|()| reflex.set_marker(frame, ReflexMarker::SimulationStart));

    self.check(slept);
  }

  /// Marks frame `frame` reaching `marker`; nothing while Reflex does not pace.
  pub(crate) fn mark(&mut self, frame: u64, marker: ReflexMarker) {
    let Some(reflex) = self.reflex.as_ref().filter(|_| self.is_pacing()) else {
      return;
    };
    let marked: Result<(), String> = reflex.set_marker(frame, marker);

    self.check(marked);
  }

  /// The driver's latency report of the recent frames while Reflex paces them.
  pub(crate) fn read_latency(&self) -> Option<ReflexLatencyReport> {
    self.reflex.as_ref().filter(|_| self.is_pacing())?.get_latency()
  }

  /// Stops Reflex on this GPU for good where `result` failed.
  fn check(&mut self, result: Result<(), String>) {
    if let Err(reason) = result {
      self.refuse(reason);
    }
  }

  /// Logs why Reflex is unavailable and lets it go, the frames paced as without it.
  fn refuse(&mut self, reason: String) {
    log::warn!("NVIDIA Reflex is unavailable: {reason}; the renderer paces the frames itself");
    self.reflex = None;
    self.mode = None;
    self.is_refused = true;
  }
}
