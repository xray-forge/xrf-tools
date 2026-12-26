use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::{self, JoinHandle};

use xrf_editor_core::TauriResult;

use crate::viewer::recording::writer::{
  MediaProbe, MediaSession, MediaSink, RecordFormat, RecordSample, RecordSummary,
};

/// Writes a recording as fragmented MP4 on a separate thread, which holds Media Foundation and the Sink Writer.
///
/// A few samples are queued, and a write waits while the queue is full. Dropping an unfinished writer finishes the file
/// with the samples received and waits for the thread, so the file is closed when the drop returns.
pub(crate) struct RecordWriter {
  /// Sending end of the queue, dropped to end the thread.
  samples: Option<SyncSender<RecordSample>>,
  thread: Option<JoinHandle<TauriResult<RecordSummary>>>,
  /// Error of a thread that stopped early, kept by a failed write for `finish` to return.
  failure: Option<String>,
}

impl RecordWriter {
  /// Number of samples queued before a write waits.
  const QUEUED: usize = 4;

  /// Starts writing a recording of `format` into `file`, replacing an existing one.
  ///
  /// A failed open removes the file, which the Sink Writer creates before refusing the stream.
  ///
  /// # Errors
  ///
  /// Returns an error when Media Foundation does not load or start, or the writer refuses a stream of `format`.
  pub(crate) fn start(file: PathBuf, format: RecordFormat) -> TauriResult<Self> {
    MediaProbe::MEDIA_FOUNDATION.load()?;

    let (samples, received) = sync_channel::<RecordSample>(Self::QUEUED);
    let (opened, opening) = sync_channel::<TauriResult>(1);
    let written: PathBuf = file.clone();
    let thread: JoinHandle<TauriResult<RecordSummary>> = thread::Builder::new()
      .name(String::from("xrf-record"))
      .spawn(move || Self::write_all(&written, format, &received, &opened))
      .map_err(|error| format!("The recording cannot start: {error}"))?;
    let mut writer: Self = Self {
      samples: Some(samples),
      thread: Some(thread),
      failure: None,
    };
    let refused: String = match opening.recv() {
      Ok(Ok(())) => return Ok(writer),
      Ok(Err(error)) => {
        let _ = Self::join(writer.thread.take());

        error
      }
      Err(_) => writer.take_error(),
    };

    let _ = xrf_fs::remove_file(&file);

    Err(refused)
  }

  /// Passes `sample` to the writer's thread, waiting while its queue is full.
  ///
  /// # Errors
  ///
  /// Returns the writer's error when it has stopped.
  pub(crate) fn write(&mut self, sample: RecordSample) -> TauriResult {
    let sent: bool = self
      .samples
      .as_ref()
      .is_some_and(|samples| samples.send(sample).is_ok());

    if sent { Ok(()) } else { Err(self.take_error()) }
  }

  /// Writes every queued sample, closes the file and returns a summary.
  ///
  /// # Errors
  ///
  /// Returns the writer's error when it has stopped, or an error when the file cannot be finished.
  pub(crate) fn finish(mut self) -> TauriResult<RecordSummary> {
    self.close()
  }

  /// Closes the queue and waits for the thread to finish the file.
  fn close(&mut self) -> TauriResult<RecordSummary> {
    self.samples = None;

    match self.failure.take() {
      Some(failure) => Err(failure),
      None => Self::join(self.thread.take()),
    }
  }

  /// Joins a writer thread that ended early and keeps its error, which `finish` and every later write return.
  fn take_error(&mut self) -> String {
    if let Some(failure) = &self.failure {
      return failure.clone();
    }

    let failure: String = Self::join(self.thread.take())
      .err()
      .unwrap_or_else(|| String::from("The recording ended early"));

    self.failure = Some(failure.clone());

    failure
  }

  fn join(thread: Option<JoinHandle<TauriResult<RecordSummary>>>) -> TauriResult<RecordSummary> {
    thread
      .ok_or("The recording stopped already")?
      .join()
      .map_err(|_| String::from("The recording stopped on a panic"))?
  }

  /// Runs the writer thread: opens the file, reports it on `opened`, writes each sample until the queue closes, then
  /// closes the file.
  fn write_all(
    file: &Path,
    format: RecordFormat,
    samples: &Receiver<RecordSample>,
    opened: &SyncSender<TauriResult>,
  ) -> TauriResult<RecordSummary> {
    let session: MediaSession = MediaSession::start().inspect_err(|error| {
      let _ = opened.send(Err(error.clone()));
    })?;
    // The block releases the sink's objects before Media Foundation shuts down, on success or failure: a hardware
    // encoder released after the shutdown can fault.
    let written: TauriResult<RecordSummary> = {
      let mut sink: MediaSink = MediaSink::open(file, format).inspect_err(|error| {
        let _ = opened.send(Err(error.clone()));
      })?;
      let _ = opened.send(Ok(()));

      samples
        .iter()
        .try_for_each(|sample| sink.write(sample))
        .and_then(|()| sink.finish())
    };

    drop(session);

    written
  }
}

impl Drop for RecordWriter {
  fn drop(&mut self) {
    if self.thread.is_some() {
      let _ = self.close();
    }
  }
}
