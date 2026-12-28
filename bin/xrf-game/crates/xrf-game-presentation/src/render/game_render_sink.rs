use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Waker;
use std::time::Instant;

use xrf_renderer_contract::{
  RenderEventSink, RenderFrameReport, RenderLoadReport, RenderSettleReport, RenderViewportEvent,
};

use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_hitch_log::GameHitchLog;

/// Receives the renderer's viewport events on the render thread and stores the latest state for the main thread.
///
/// It logs draw failures and, in a development run, slow frames. It wakes the main thread when the shown level first
/// becomes ready, when a cut settles, and when the view starts or stops being drawn, since a load or a cover waits for
/// these. The rest is read at the main thread's next work.
pub(crate) struct GameRenderSink {
  /// Shown scene, the only one whose load reports are kept, or [`Self::NO_SCENE`].
  pub(crate) scene: Arc<AtomicU64>,
  pub(crate) ready: Arc<AtomicBool>,
  pub(crate) load: Arc<Mutex<Option<RenderLoadReport>>>,
  pub(crate) settle: Arc<Mutex<RenderSettleReport>>,
  pub(crate) drawn: Arc<AtomicU64>,
  pub(crate) frame: Arc<Mutex<Option<Arc<RenderFrameReport>>>>,
  pub(crate) frame_times: Arc<Mutex<GameFrameTimes>>,
  pub(crate) hitch_log: Arc<Mutex<GameHitchLog>>,
  pub(crate) waker: Waker,
}

impl GameRenderSink {
  /// Scene value while no level shows, above every scene id.
  pub(crate) const NO_SCENE: u64 = u64::MAX;
}

impl RenderEventSink for GameRenderSink {
  fn send(&self, event: RenderViewportEvent) -> bool {
    match event {
      RenderViewportEvent::Failure { message } => log::error!("The renderer cannot draw the game's view: {message}"),
      RenderViewportEvent::Recovery => log::info!("The renderer draws the game's view again"),
      // A late report of a scene hidden since does not describe the shown level.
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

        let mut frame_times: MutexGuard<'_, GameFrameTimes> =
          self.frame_times.lock().unwrap_or_else(PoisonError::into_inner);

        frame_times.follow_cover(report.is_covered);
        frame_times.push(&report.frame_times);
        drop(frame_times);

        // A loading view hides the frames of a load.
        if !report.is_covered && !report.hitches.is_empty() {
          let line: Option<String> = self
            .hitch_log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .record(&report.hitches, Instant::now());

          if let Some(line) = line {
            log::info!("{line}");
          }
        }

        // The report is shared, so a reader on the main thread only copies a reference under the lock.
        *self.frame.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::from(report));
      }
      RenderViewportEvent::Applied { .. } => {}
    }

    true
  }
}
