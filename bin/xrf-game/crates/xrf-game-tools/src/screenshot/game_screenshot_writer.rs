use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::thread::{self, JoinHandle};

use xrf_game_presentation::{GameScreenshotAnswer, GameScreenshotRequest};

use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;

/// Thread that writes every screenshot, so frame waits and encoding never block the main thread.
///
/// Encoding takes about 2 s for a 4K player shot and tens of milliseconds for a capture. Jobs run in request order, and
/// those past [`Self::MOST_PENDING`] unanswered ones are refused. Each answer is logged and wakes the main thread. On
/// drop, jobs still without a frame are refused, the rest are written, and the thread is joined.
#[derive(Debug)]
pub(crate) struct GameScreenshotWriter {
  /// Job channel to the thread; `None` once the writer is ending.
  jobs: Option<Sender<GameScreenshotJob>>,
  /// Count of jobs not yet answered.
  pending: Arc<AtomicUsize>,
  /// Whether the game is ending, so jobs stop waiting for frames.
  ending: Arc<AtomicBool>,
  /// Writer thread, joined on drop.
  thread: Option<JoinHandle<()>>,
}

impl GameScreenshotWriter {
  /// Limit of unanswered jobs, which can hold about 270 MB of 4K frames.
  pub(crate) const MOST_PENDING: usize = 8;

  /// Name of the writer thread.
  const THREAD: &'static str = "xrf-screenshots";

  /// Refusal once the thread is gone.
  const ENDED: &'static str = "the screenshot writer has ended";

  /// Starts the writer, which files into `directories` and wakes the main thread through `waker` after each answer.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot be started.
  pub(crate) fn start(directories: GameScreenshotDirectories, waker: Waker) -> std::io::Result<Self> {
    let (jobs, taken): (Sender<GameScreenshotJob>, Receiver<GameScreenshotJob>) = mpsc::channel();
    let pending: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let ending: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let thread: JoinHandle<()> = thread::Builder::new().name(String::from(Self::THREAD)).spawn({
      let pending: Arc<AtomicUsize> = Arc::clone(&pending);
      let ending: Arc<AtomicBool> = Arc::clone(&ending);

      // Runs until the writer drops its end of the queue.
      move || {
        while let Ok(job) = taken.recv() {
          let answer: GameScreenshotAnswer = job.run(&directories, &ending);

          Self::log(&answer);
          pending.fetch_sub(1, Ordering::AcqRel);
          // The requester may be gone, so a failed send is ignored.
          let _ = job.reply.send(answer);
          waker.wake_by_ref();
        }
      }
    })?;

    Ok(Self {
      jobs: Some(jobs),
      pending,
      ending,
      thread: Some(thread),
    })
  }

  /// Returns the refusal of a new shot when [`Self::MOST_PENDING`] jobs are waiting, or `None` when there is room.
  ///
  /// Check it before requesting a frame from the renderer, so a refused shot costs nothing.
  pub(crate) fn check_room(&self) -> Option<String> {
    let pending: usize = self.pending.load(Ordering::Acquire);

    (pending >= Self::MOST_PENDING).then(|| {
      format!(
        "{pending} screenshots are still being written, the most the writer holds; take this one once they are saved"
      )
    })
  }

  /// Sends `job` to the thread, or refuses it when there is no room or the thread is gone.
  pub(crate) fn write(&self, job: GameScreenshotJob) {
    if let Some(reason) = self.check_room() {
      return GameScreenshotRequest::refuse(&job.reply, reason);
    }

    let Some(jobs) = &self.jobs else {
      return GameScreenshotRequest::refuse(&job.reply, String::from(Self::ENDED));
    };

    self.pending.fetch_add(1, Ordering::AcqRel);

    if let Err(sent) = jobs.send(job) {
      self.pending.fetch_sub(1, Ordering::AcqRel);
      GameScreenshotRequest::refuse(&sent.0.reply, String::from(Self::ENDED));
    }
  }

  /// Logs a saved file at info, or a failure's reason as a warning.
  fn log(answer: &GameScreenshotAnswer) {
    match answer {
      Ok(saved) => log::info!(
        target: GameScreenshotRequest::TARGET,
        "Screenshot saved to '{}': {} x {} px, {} bytes",
        saved.path.display(),
        saved.width_px,
        saved.height_px,
        saved.size_bytes
      ),
      Err(reason) => log::warn!(target: GameScreenshotRequest::TARGET, "Screenshot not saved: {reason}"),
    }
  }
}

impl Drop for GameScreenshotWriter {
  /// Stops frame waits, lets the thread answer the remaining jobs and joins it.
  fn drop(&mut self) {
    self.ending.store(true, Ordering::Release);
    self.jobs = None;

    if let Some(thread) = self.thread.take()
      && thread.join().is_err()
    {
      log::error!(target: GameScreenshotRequest::TARGET, "The screenshot writer's thread panicked");
    }
  }
}
