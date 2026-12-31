use std::time::Duration;

use xrf_error::XrfError;
use xrf_renderer_contract::RenderViewportJob;

use super::RenderViewport;
use crate::capture::capture_job::CaptureJob;
use crate::capture::record::record_job::RecordJob;
use crate::capture::sequence::sequence_job::SequenceJob;

impl RenderViewport {
  /// Returns the running sequence, if any.
  pub(crate) fn get_sequence(&self) -> Option<&SequenceJob> {
    self.sequence.as_ref().filter(|sequence| !sequence.is_ended())
  }

  pub(crate) fn get_sequence_mut(&mut self) -> Option<&mut SequenceJob> {
    self.sequence.as_mut().filter(|sequence| !sequence.is_ended())
  }

  /// Starts a sequence drawn by the viewport's own view.
  pub(crate) fn start_sequence(&mut self, sequence: SequenceJob) {
    self.sequence = Some(sequence);
  }

  /// Stops the sequence and sends `reason` to its caller.
  pub(crate) fn stop_sequence(&mut self, reason: &str) {
    if let Some(mut sequence) = self.sequence.take() {
      sequence.stop(XrfError::invalid(reason.to_string()));
    }
  }

  /// Returns whether the viewport's own view draws a sequence; its frames are drawn whatever the window shows.
  pub(crate) fn is_capturing_sequence(&self) -> bool {
    self.get_sequence().is_some()
  }

  /// Returns the running recording, if any.
  pub(crate) fn get_record_mut(&mut self) -> Option<&mut RecordJob> {
    self.record.as_mut().filter(|record| !record.is_ended())
  }

  pub(crate) fn is_recording(&self) -> bool {
    self.record.as_ref().is_some_and(|record| !record.is_ended())
  }

  pub(crate) fn start_record(&mut self, record: RecordJob) {
    self.record = Some(record);
  }

  /// Stops the recording and sends `reason` to its receiver.
  pub(crate) fn stop_record(&mut self, reason: &str) {
    if let Some(mut record) = self.record.take() {
      record.stop(XrfError::invalid(reason.to_string()));
    }
  }

  /// Returns the running capture of a level map or an object, if any.
  pub(crate) fn get_capture(&self) -> Option<&CaptureJob> {
    self.capture.as_ref().filter(|capture| !capture.is_ended())
  }

  pub(crate) fn get_capture_mut(&mut self) -> Option<&mut CaptureJob> {
    self.capture.as_mut().filter(|capture| !capture.is_ended())
  }

  /// Starts a capture drawn beside the viewport's own frames.
  pub(crate) fn start_capture(&mut self, capture: CaptureJob) {
    self.capture = Some(capture);
  }

  /// Stops the capture and sends `reason` to its caller.
  pub(crate) fn stop_capture(&mut self, reason: &str) {
    if let Some(mut capture) = self.capture.take() {
      capture.stop(XrfError::invalid(reason.to_string()));
    }
  }

  /// Returns the time at which the running capture holds its view's animation and the texture sequences.
  ///
  /// Returns `None` without a capture, or while its scene is not shown yet.
  pub(crate) fn get_held_time(&self) -> Option<Duration> {
    self
      .get_capture()
      .filter(|capture| self.get_shown_scene() == Some(capture.get_scene()))
      .map(CaptureJob::get_held_time)
  }

  /// Returns whether the viewport captures a level map or an object.
  pub(crate) fn is_capturing(&self) -> bool {
    self.get_capture().is_some()
  }

  /// Returns whether the viewport's own picture is drawn this frame, as a screenshot needs; `false` while a sequence
  /// waits for readbacks.
  pub(crate) fn is_drawing_own_picture(&self) -> bool {
    self.get_sequence().is_none_or(SequenceJob::is_drawing)
  }

  /// Returns the kind of the running long job, if any.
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

  /// Sends finished results to the callers of its long jobs and drops the jobs that ended.
  pub(crate) fn poll_jobs(&mut self) {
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
