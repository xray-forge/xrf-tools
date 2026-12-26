use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use xrf_game_console::Pending;
use xrf_game_devtools::DevtoolsSettingChoice;
use xrf_renderer_contract::{RenderBackend, RenderBackendAvailability, RenderDeviceReport};
use xrf_renderer_core::RenderGpu;

/// GPUs offered by the graphics panel for `render.gpu` (`RenderGpu::LIST`).
///
/// They are listed once per run on another thread, for the view's backend, when the panel first fills with a GPU
/// started.
#[derive(Debug, Default)]
pub(crate) struct GameGpuChoices {
  /// Listing in progress.
  pending: Option<Pending<Vec<DevtoolsSettingChoice>>>,
  /// Listed GPUs, each a setting word labelled by name; empty before the listing ends or after it failed.
  choices: Vec<DevtoolsSettingChoice>,
  /// Whether the listing was started.
  is_asked: bool,
}

impl GameGpuChoices {
  /// Name of the listing thread.
  const THREAD: &'static str = "gpu-list";

  /// Failure when the listing thread ended without an answer.
  const LOST: &'static str = "the GPU listing ended without an answer";

  /// Starts the listing for `device`'s backend once and takes its answer when it comes.
  ///
  /// Returns whether the GPUs arrived in this call, so the settings must be listed again.
  pub(crate) fn follow(&mut self, device: Option<&RenderDeviceReport>, now: Instant) -> bool {
    if let Some(device) = device
      && !self.is_asked
    {
      self.is_asked = true;
      self.pending = Self::ask(device.backend);
    }

    let Some(answer) = self.pending.as_mut().and_then(|pending| pending.try_take(now)) else {
      return false;
    };

    self.pending = None;

    match answer {
      Ok(choices) => {
        self.choices = choices;

        true
      }
      Err(reason) => {
        log::warn!("The graphics panel lists no GPUs: {reason}");

        false
      }
    }
  }

  /// Returns the choices of supplied list `list`: the GPUs for `RenderGpu::LIST`, else none.
  pub(crate) fn list(&self, list: &str) -> Vec<DevtoolsSettingChoice> {
    if list == RenderGpu::LIST {
      self.choices.clone()
    } else {
      Vec::new()
    }
  }

  /// Creates the choices of `availability`'s GPUs, labelled by name and word so two of one name differ.
  ///
  /// A backend that cannot draw is logged with its reason.
  pub(crate) fn create_choices(availability: RenderBackendAvailability) -> Vec<DevtoolsSettingChoice> {
    if let Some(reason) = &availability.reason {
      log::warn!(
        "The graphics panel lists no {} GPUs: {reason}",
        availability.backend.get_label()
      );
    }

    availability
      .gpus
      .into_iter()
      .map(|gpu| DevtoolsSettingChoice {
        word: gpu.gpu.to_string(),
        label: format!("{} ({})", gpu.name, gpu.gpu),
      })
      .collect()
  }

  /// Lists `backend`'s GPUs on a new thread, or logs and returns `None` when the thread cannot start.
  fn ask(backend: RenderBackend) -> Option<Pending<Vec<DevtoolsSettingChoice>>> {
    let (reply, answer) = mpsc::channel();
    let spawned: std::io::Result<thread::JoinHandle<()>> =
      thread::Builder::new().name(String::from(Self::THREAD)).spawn(move || {
        // The panel may already be gone, so a failed send is ignored.
        let _ = reply.send(xrf_renderer::probe_render_backend(backend));
      });

    match spawned {
      Ok(_) => Some(Pending::new(answer, Self::create_choices, Self::LOST)),
      Err(error) => {
        log::warn!("The graphics panel lists no GPUs: {error}");

        None
      }
    }
  }
}
