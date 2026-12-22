use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Waker;

use xrf_renderer_contract::{
  RenderEventSink, RenderFrameReport, RenderLoadReport, RenderSettleReport, RenderViewportEvent,
};

use crate::render::game_frame_times::GameFrameTimes;

/// Viewport event sink for the renderer: logs draw failures and stores load progress and readiness of the shown scene,
/// the latest numbered cut the view drew whole, drawn frame count, the latest shared frame report and recent
/// frame times. It wakes the main thread when the shown level first becomes ready, which ends the load, when a cut
/// settles, which lifts a cover, and when the view starts or stops being drawn, which a load waits on; the rest is read
/// when the main thread next has work.
pub(crate) struct GameRenderSink {
  /// Scene shown, whose load reports alone are kept; [`Self::NO_SCENE`] while none.
  pub(crate) scene: Arc<AtomicU64>,
  pub(crate) ready: Arc<AtomicBool>,
  pub(crate) load: Arc<Mutex<Option<RenderLoadReport>>>,
  pub(crate) settle: Arc<Mutex<RenderSettleReport>>,
  pub(crate) drawn: Arc<AtomicU64>,
  pub(crate) frame: Arc<Mutex<Option<Arc<RenderFrameReport>>>>,
  pub(crate) frame_times: Arc<Mutex<GameFrameTimes>>,
  pub(crate) waker: Waker,
}

impl GameRenderSink {
  /// Scene value while no level is shown, past every scene id.
  pub(crate) const NO_SCENE: u64 = u64::MAX;
}

impl RenderEventSink for GameRenderSink {
  fn send(&self, event: RenderViewportEvent) -> bool {
    match event {
      RenderViewportEvent::Failure { message } => log::error!("The renderer cannot draw the game's view: {message}"),
      RenderViewportEvent::Recovery => log::info!("The renderer draws the game's view again"),
      // A report of a scene hidden since, read before it was let go, tells nothing of the level shown.
      RenderViewportEvent::Load { report } if u64::from(report.scene) != self.scene.load(Ordering::Acquire) => {}
      RenderViewportEvent::Load { report } => {
        let is_first_ready: bool = report.is_ready && !self.ready.swap(true, Ordering::AcqRel);

        *self.load.lock().unwrap_or_else(PoisonError::into_inner) = Some(report);

        if is_first_ready {
          self.waker.wake_by_ref();
        }
      }
      RenderViewportEvent::Settle { report } if u64::from(report.scene) != self.scene.load(Ordering::Acquire) => {}
      RenderViewportEvent::Settle { report } => {
        let before: RenderSettleReport =
          std::mem::replace(&mut *self.settle.lock().unwrap_or_else(PoisonError::into_inner), report);

        if report.settled != before.settled || report.is_hidden != before.is_hidden {
          self.waker.wake_by_ref();
        }
      }
      RenderViewportEvent::Frame { report } => {
        self.drawn.fetch_add(1, Ordering::AcqRel);
        self
          .frame_times
          .lock()
          .unwrap_or_else(PoisonError::into_inner)
          .push(&report.frame_times);
        // Shared on the render thread, so a reader on the main thread takes only a reference under the lock.
        *self.frame.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::from(report));
      }
      RenderViewportEvent::Applied { .. } => {}
    }

    true
  }
}
