use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::thread::{self, JoinHandle};

use crate::screenshot::file::game_screenshot_folders::GameScreenshotFolders;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;

/// The one thread every screenshot is written on, the console's, the key's, the bar's and the bridge's alike, so
/// neither waiting for the frame nor encoding a 4K picture (about two seconds for a player's, tens of milliseconds for
/// a capture: `GameScreenshotPlace::get_compression`) holds the main thread. It takes jobs in the order asked, at most
/// [`Self::MOST_PENDING`] not yet answered, a full 4K frame each held in memory: one past
/// that is refused with its reason, never queued. Each job is answered on its own reply, with the main thread woken to
/// take the answer, and logged. Dropped with the game, it lets the jobs whose frame never came go with a reason, writes
/// those whose frame came, and ends before the game does; no job leaves a part-written file
/// (`GameScreenshotName::write`).
#[derive(Debug)]
pub(crate) struct GameScreenshotWriter {
  /// Where jobs are handed to the thread, none once it was told to end.
  jobs: Option<Sender<GameScreenshotJob>>,
  /// How many jobs were handed over and not yet answered.
  pending: Arc<AtomicUsize>,
  /// Whether the game is ending, so a job waits no more for its frame.
  ending: Arc<AtomicBool>,
  /// The thread, joined as the writer drops.
  thread: Option<JoinHandle<()>>,
}

impl GameScreenshotWriter {
  /// The most jobs handed over and not yet answered: a burst's worth, about 270 MB of 4K frames held at most.
  pub(crate) const MOST_PENDING: usize = 8;

  /// The thread's name, as a debugger and a profile show it.
  const THREAD: &'static str = "xrf-screenshots";

  /// The target its records are logged under.
  const TARGET: &'static str = "xrf_game::screenshot";

  /// Why a shot is refused once the thread is gone.
  const ENDED: &'static str = "the screenshot writer has ended";

  /// The writer filing into `folders`, waking the main thread through `waker` as each job is answered.
  ///
  /// # Errors
  ///
  /// Returns why its thread cannot be started.
  pub(crate) fn start(folders: GameScreenshotFolders, waker: Waker) -> std::io::Result<Self> {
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
          let answer: GameScreenshotAnswer = job.run(&folders, &ending);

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

  /// Why a shot asked now would be refused, none where the writer takes it: [`Self::MOST_PENDING`] jobs wait already.
  /// Asked before the renderer is asked for the frame, so a refused shot costs it nothing.
  pub(crate) fn check_room(&self) -> Option<String> {
    let pending: usize = self.pending.load(Ordering::Acquire);

    (pending >= Self::MOST_PENDING).then(|| {
      format!(
        "{pending} screenshots are still being written, the most the writer holds; take this one once they are saved"
      )
    })
  }

  /// Hands `job` to the thread, or answers it at once with why not: no room ([`Self::check_room`]) or a thread gone.
  pub(crate) fn write(&self, job: GameScreenshotJob) {
    if let Some(reason) = self.check_room() {
      return Self::refuse(&job.reply, reason);
    }

    let Some(jobs) = &self.jobs else {
      return Self::refuse(&job.reply, String::from(Self::ENDED));
    };

    self.pending.fetch_add(1, Ordering::AcqRel);

    if let Err(sent) = jobs.send(job) {
      self.pending.fetch_sub(1, Ordering::AcqRel);
      Self::refuse(&sent.0.reply, String::from(Self::ENDED));
    }
  }

  /// Answers a shot refused for `reason` on its `reply`, logged.
  pub(crate) fn refuse(reply: &Sender<GameScreenshotAnswer>, reason: String) {
    log::warn!(target: Self::TARGET, "Screenshot refused: {reason}");
    // A reply nobody takes any more needs no answer.
    let _ = reply.send(Err(reason));
  }

  /// Logs what a job came to: the file saved, at info, or why none was, as a warning.
  fn log(answer: &GameScreenshotAnswer) {
    match answer {
      Ok(saved) => log::info!(
        target: Self::TARGET,
        "Screenshot saved to '{}': {} x {} px, {} bytes",
        saved.path.display(),
        saved.width_px,
        saved.height_px,
        saved.size_bytes
      ),
      Err(reason) => log::warn!(target: Self::TARGET, "Screenshot not saved: {reason}"),
    }
  }
}

impl Drop for GameScreenshotWriter {
  /// Ends the thread with the game: no job waits for its frame any more, the jobs left are answered, and the thread is
  /// joined, so nothing it writes outlives the game.
  fn drop(&mut self) {
    self.ending.store(true, Ordering::Release);
    self.jobs = None;

    if let Some(thread) = self.thread.take()
      && thread.join().is_err()
    {
      log::error!(target: Self::TARGET, "The screenshot writer's thread panicked");
    }
  }
}
