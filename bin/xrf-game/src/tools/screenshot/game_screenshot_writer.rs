use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_renderer_contract::RenderCapture;

use crate::layer::game_layer_context::GameLayerContext;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_taker::GameScreenshotTaker;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::tools::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::tools::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::tools::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::tools::screenshot::game_screenshot_metadata::GameScreenshotMetadata;

/// Single thread writing every screenshot, so frame waits and encoding (about two seconds for a 4K player shot, tens of
/// milliseconds for a capture) never hold the main thread. Jobs run in request order with at most
/// [`Self::MOST_PENDING`] unanswered, each holding a 4K frame; more are refused, never queued. Each job is answered on
/// its reply, waking the main thread, and logged; on drop, jobs without a frame are refused, the rest written, and the
/// thread ends before the game. It is the game's screenshot taker in every run (`GameScreenshotTaker`).
#[derive(Debug)]
pub(crate) struct GameScreenshotWriter {
  /// Job channel to the thread; `None` once told to end.
  jobs: Option<Sender<GameScreenshotJob>>,
  /// Count of jobs handed over and not yet answered.
  pending: Arc<AtomicUsize>,
  /// Whether the game is ending, so jobs stop waiting for frames.
  ending: Arc<AtomicBool>,
  /// Writer thread, joined on drop.
  thread: Option<JoinHandle<()>>,
}

impl GameScreenshotWriter {
  /// Maximum unanswered jobs: a burst, holding at most about 270 MB of 4K frames.
  pub(crate) const MOST_PENDING: usize = 8;

  /// Thread name shown in debuggers and profiles.
  const THREAD: &'static str = "xrf-screenshots";

  /// Refusal reason once the thread is gone.
  const ENDED: &'static str = "the screenshot writer has ended";

  /// Starts the writer filing into `directories`, waking the main thread through `waker` as each job is answered.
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

      // Each job taken in order run to its answer, logged and sent, the main thread woken, until the writer drops its
      // end of the queue.
      move || {
        while let Ok(job) = taken.recv() {
          let answer: GameScreenshotAnswer = job.run(&directories, &ending);

          Self::log(&answer);
          pending.fetch_sub(1, Ordering::AcqRel);
          // A reply nobody takes any more needs no answer.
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

  /// Returns why a shot asked now would be refused, [`Self::MOST_PENDING`] jobs already waiting; `None` when it fits.
  /// Checked before asking the renderer, so a refused shot costs nothing.
  pub(crate) fn check_room(&self) -> Option<String> {
    let pending: usize = self.pending.load(Ordering::Acquire);

    (pending >= Self::MOST_PENDING).then(|| {
      format!(
        "{pending} screenshots are still being written, the most the writer holds; take this one once they are saved"
      )
    })
  }

  /// Hands `job` to the thread, or refuses it at once when there is no room ([`Self::check_room`]) or the thread is
  /// gone.
  pub(crate) fn write(&self, job: GameScreenshotJob) {
    if let Some(reason) = self.check_room() {
      return GameScreenshotAsk::refuse(&job.reply, reason);
    }

    let Some(jobs) = &self.jobs else {
      return GameScreenshotAsk::refuse(&job.reply, String::from(Self::ENDED));
    };

    self.pending.fetch_add(1, Ordering::AcqRel);

    if let Err(sent) = jobs.send(job) {
      self.pending.fetch_sub(1, Ordering::AcqRel);
      GameScreenshotAsk::refuse(&sent.0.reply, String::from(Self::ENDED));
    }
  }

  /// Logs a job result: the saved file at info, or the reason as a warning.
  fn log(answer: &GameScreenshotAnswer) {
    match answer {
      Ok(saved) => log::info!(
        target: GameScreenshotAsk::TARGET,
        "Screenshot saved to '{}': {} x {} px, {} bytes",
        saved.path.display(),
        saved.width_px,
        saved.height_px,
        saved.size_bytes
      ),
      Err(reason) => log::warn!(target: GameScreenshotAsk::TARGET, "Screenshot not saved: {reason}"),
    }
  }
}

impl GameScreenshotTaker for GameScreenshotWriter {
  /// Takes the shot of the current view: where the game stands read into the metadata now, the frame provided by the
  /// renderer (`GameView::screenshot` for clean, the presented frame with tools) and saved by the writer's thread, or
  /// refused at once when the writer has no room.
  fn take(&self, ask: GameScreenshotAsk, context: &GameLayerContext<'_>) {
    let GameScreenshotAsk { kind, place, reply } = ask;

    // Refused before the renderer is asked, so a burst past the writer's room draws nothing more.
    if let Some(reason) = self.check_room() {
      return GameScreenshotAsk::refuse(&reply, reason);
    }

    let asked: Instant = Instant::now();
    let metadata: GameScreenshotMetadata = GameScreenshotMetadata::of(
      &GamePresentationStatus::read(context, asked),
      context.view.get_frame_report().as_deref(),
      kind,
    );
    let frame: Receiver<XrfResult<RenderCapture>> = if kind.is_tools() {
      context.view.capture()
    } else {
      context.view.screenshot()
    };

    self.write(GameScreenshotJob {
      frame,
      name: GameScreenshotName {
        place,
        time: GameScreenshotTime::read_local(),
        level: metadata.level.clone(),
      },
      metadata,
      asked,
      reply,
    });
  }
}

impl Drop for GameScreenshotWriter {
  /// Ends the thread with the game: stops frame waits, answers remaining jobs and joins the thread, so no write
  /// outlives the game.
  fn drop(&mut self) {
    self.ending.store(true, Ordering::Release);
    self.jobs = None;

    if let Some(thread) = self.thread.take()
      && thread.join().is_err()
    {
      log::error!(target: GameScreenshotAsk::TARGET, "The screenshot writer's thread panicked");
    }
  }
}
