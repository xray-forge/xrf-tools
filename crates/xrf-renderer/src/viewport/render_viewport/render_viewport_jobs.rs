use std::time::Duration;

use xrf_error::XrfError;
use xrf_renderer_contract::RenderViewportJob;

use super::RenderViewport;
use crate::capture::capture_job::CaptureJob;
use crate::capture::record::record_job::RecordJob;
use crate::capture::sequence::sequence_job::SequenceJob;

impl RenderViewport {
  /// The sequence its own view draws, while one runs.
  pub(crate) fn get_sequence(&self) -> Option<&SequenceJob> {
    self.sequence.as_ref().filter(|sequence| !sequence.is_ended())
  }

  pub(crate) fn get_sequence_mut(&mut self) -> Option<&mut SequenceJob> {
    self.sequence.as_mut().filter(|sequence| !sequence.is_ended())
  }

  /// Starts a sequence its own view draws.
  pub(crate) fn start_sequence(&mut self, sequence: SequenceJob) {
    self.sequence = Some(sequence);
  }

  /// Stops the sequence it draws, telling its caller why.
  pub(crate) fn stop_sequence(&mut self, reason: &str) {
    if let Some(mut sequence) = self.sequence.take() {
      sequence.stop(XrfError::invalid(reason.to_string()));
    }
  }

  /// Whether its own view draws a sequence, whose frames are drawn whatever its window shows.
  pub(crate) fn is_capturing_sequence(&self) -> bool {
    self.get_sequence().is_some()
  }

  /// Its running recording, if any.
  pub(crate) fn get_record_mut(&mut self) -> Option<&mut RecordJob> {
    self.record.as_mut().filter(|record| !record.is_ended())
  }

  pub(crate) fn is_recording(&self) -> bool {
    self.record.as_ref().is_some_and(|record| !record.is_ended())
  }

  pub(crate) fn start_record(&mut self, record: RecordJob) {
    self.record = Some(record);
  }

  /// Stops its recording, sending `reason` to the recorder.
  pub(crate) fn stop_record(&mut self, reason: &str) {
    if let Some(mut record) = self.record.take() {
      record.stop(XrfError::invalid(reason.to_string()));
    }
  }

  /// The level map, cubemap or object it captures, while one runs.
  pub(crate) fn get_capture(&self) -> Option<&CaptureJob> {
    self.capture.as_ref().filter(|capture| !capture.is_ended())
  }

  pub(crate) fn get_capture_mut(&mut self) -> Option<&mut CaptureJob> {
    self.capture.as_mut().filter(|capture| !capture.is_ended())
  }

  /// Starts a capture drawn in place of its own frames.
  pub(crate) fn start_capture(&mut self, capture: CaptureJob) {
    self.capture = Some(capture);
  }

  /// Stops what it captures, telling its caller why.
  pub(crate) fn stop_capture(&mut self, reason: &str) {
    if let Some(mut capture) = self.capture.take() {
      capture.stop(XrfError::invalid(reason.to_string()));
    }
  }

  /// The time the capture it draws holds all that is animated at; none while it draws none, the capture's scene yet to
  /// be shown, or one moving by the level's clock.
  pub(crate) fn get_held_time(&self) -> Option<Duration> {
    self
      .get_capture()
      .filter(|capture| self.get_shown_scene() == Some(capture.get_scene()))?
      .get_held_time()
  }

  /// Whether it captures a level map, a cubemap or an object, drawn in place of its own frames.
  pub(crate) fn is_capturing(&self) -> bool {
    self.get_capture().is_some()
  }

  /// Whether its own picture is drawn this frame, which a capture or screenshot of it needs: neither while it captures
  /// in its place, nor while its sequence waits for frames on their way back.
  pub(crate) fn is_drawing_own_picture(&self) -> bool {
    !self.is_capturing() && self.get_sequence().is_none_or(SequenceJob::is_drawing)
  }

  /// Its running long job, if any.
  pub(crate) fn get_job(&self) -> Option<RenderViewportJob> {
    if self.is_recording() {
      Some(RenderViewportJob::Recording)
    } else if self.is_capturing_sequence() {
      Some(RenderViewportJob::Sequence)
    } else if self.is_capturing() {
      Some(RenderViewportJob::Capture)
    } else {
      None
    }
  }

  /// Tells the callers of its long jobs what came back of them since, and lets go of those that ended.
  pub(super) fn poll_jobs(&mut self) {
    if let Some(capture) = self.capture.as_mut() {
      capture.poll();
    }

    if self.capture.as_ref().is_some_and(CaptureJob::is_ended) {
      self.capture = None;
    }

    if let Some(sequence) = self.sequence.as_mut() {
      sequence.poll();
    }

    if self.sequence.as_ref().is_some_and(SequenceJob::is_ended) {
      self.sequence = None;
    }

    if let Some(record) = self.record.as_mut() {
      xrf_profiler::scope!("record frames");

      record.poll();
    }

    if self.record.as_ref().is_some_and(RecordJob::is_ended) {
      self.record = None;
    }
  }
}
