use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use xrf_game_console::Pending;
use xrf_game_devtools::DevtoolsSettingChoice;
use xrf_renderer_contract::{RenderBackend, RenderBackendAvailability, RenderDeviceReport};
use xrf_renderer_core::RenderGpu;

/// The machine's GPUs as the graphics panel offers them for `render.gpu` (`RenderGpu::LIST`): listed once a run, off
/// the main thread, for the backend the view is drawn with, the first time the panel fills with a GPU started.
#[derive(Debug, Default)]
pub(crate) struct GameGpuChoices {
  /// The listing while it runs.
  pending: Option<Pending<Vec<DevtoolsSettingChoice>>>,
  /// The GPUs listed, each its word labelled by its name; empty before the listing answers and where it failed.
  choices: Vec<DevtoolsSettingChoice>,
  /// Whether the listing was started, so it runs once.
  is_asked: bool,
}

impl GameGpuChoices {
  /// Name of the listing's thread.
  const THREAD: &'static str = "gpu-list";

  /// Answer when the listing's thread ended without one.
  const LOST: &'static str = "the GPU listing ended without an answer";

  /// Starts the listing for `device`'s backend once one is started, and takes its answer once it comes. Returns
  /// whether the GPUs came in this call, so the settings are listed again with them.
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

  /// Returns the words `list` takes: the GPUs listed for `RenderGpu::LIST`, none for any other.
  pub(crate) fn list(&self, list: &str) -> Vec<DevtoolsSettingChoice> {
    if list == RenderGpu::LIST {
      self.choices.clone()
    } else {
      Vec::new()
    }
  }

  /// Returns the GPUs `availability` lists, each its word labelled by its name and word, so two of one name stay
  /// apart; none, logged, where its backend cannot draw.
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

  /// Lists `backend`'s GPUs on a thread of its own, answering through the pending listing; none, logged, where the
  /// thread cannot start.
  fn ask(backend: RenderBackend) -> Option<Pending<Vec<DevtoolsSettingChoice>>> {
    let (reply, answer) = mpsc::channel();
    let spawned: std::io::Result<thread::JoinHandle<()>> =
      thread::Builder::new().name(String::from(Self::THREAD)).spawn(move || {
        // The panel may be gone by the time the listing answers, which leaves nothing to tell.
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
