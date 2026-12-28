use std::fmt;

use serde::{Deserialize, Serialize};
use xrf_renderer_contract::RenderDeviceLoss;

use crate::crash::game_gpu_loss_end::GameGpuLossEnd;

/// Loss of a run's GPU, after which the renderer starts again. It formats as sentences.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameGpuLoss {
  /// Number of the loss in its run, from 1, which keeps apart the reports of two in one second.
  pub number: usize,
  /// Reason, as the graphics API and the driver tell it.
  pub reason: String,
  /// GPU with its graphics API and driver.
  pub gpu: String,
  /// Memory of the GPU that the run used shortly before, of what the system let it use.
  pub memory: Option<String>,
  /// End of the loss; `None` until the renderer's first start after it ends.
  pub end: Option<GameGpuLossEnd>,
}

impl GameGpuLoss {
  const MEBIBYTE: u64 = 1024 * 1024;

  /// Describes `loss`, the `number`th of its run, from which the renderer has not started again.
  pub(crate) fn of(loss: &RenderDeviceLoss, number: usize) -> Self {
    Self {
      number,
      reason: loss.reason.clone(),
      gpu: format!(
        "{} on {}, driver {}",
        loss.device.adapter,
        loss.device.backend.get_label(),
        loss.device.driver.as_deref().unwrap_or("unknown")
      ),
      memory: loss
        .used
        .zip(loss.budget)
        .map(|(used, budget)| format!("{} of {} MiB", used / Self::MEBIBYTE, budget / Self::MEBIBYTE)),
      end: None,
    }
  }
}

impl fmt::Display for GameGpuLoss {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "The game lost its GPU: {}. It was {}", self.reason, self.gpu)?;

    if let Some(memory) = &self.memory {
      write!(formatter, ", with {memory} in use shortly before")?;
    }

    match &self.end {
      Some(GameGpuLossEnd::Restarted { milliseconds }) => {
        write!(formatter, ". The renderer started again after {milliseconds} ms.")
      }
      Some(GameGpuLossEnd::Failed { reason }) => write!(formatter, ". The renderer cannot start again: {reason}."),
      None => write!(formatter, ". The renderer has not started again."),
    }
  }
}
