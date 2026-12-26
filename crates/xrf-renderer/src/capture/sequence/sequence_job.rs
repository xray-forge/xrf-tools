use std::sync::mpsc::Sender;
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::RenderSequenceCapture;

use crate::capture::sequence::sequence_event::SequenceEvent;
use crate::capture::sequence::sequence_frame::SequenceFrame;
use crate::capture::sequence::sequence_shot::SequenceShot;

/// Stage of a sequence: drawing a sample of a frame, counted from the first warm-up frame, or awaiting the last
/// readbacks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SequenceStage {
  Drawing { frame: u32, sample: u32 },
  Reading,
}

/// Sequence of frames drawn in a viewport through its own view, at its own fixed times.
///
/// All scenes and the world follow its times while it draws; the frame clock resumes after the last frame. It is public
/// for [`Self::MOST_SAMPLES`].
pub struct SequenceJob {
  sequence: RenderSequenceCapture,
  stage: SequenceStage,
  /// Frames being read back.
  in_flight: Vec<SequenceShot>,
  events: Sender<SequenceEvent>,
  is_ended: bool,
}

impl SequenceJob {
  /// Maximum frames of a sequence, and maximum samples per frame of a reference.
  pub(crate) const MOST_FRAMES: u32 = 480;
  pub const MOST_SAMPLES: u32 = 256;
  /// Latest scene time of a sequence frame, in seconds: a year, well within the platform clock's range.
  pub(crate) const LATEST_SECONDS: f64 = 365.0 * 24.0 * 3600.0;

  /// Maximum frames being read back at once; at the limit the sequence waits with its clock held.
  pub(crate) const MOST_IN_FLIGHT: usize = 8;

  /// Creates a sequence after validating it.
  ///
  /// # Errors
  ///
  /// Returns an error when frames are outside `1..=MOST_FRAMES`, warm-up frames exceed `MOST_FRAMES`, samples are
  /// outside `1..=MOST_SAMPLES`, the step is not positive, the start is negative or not finite, or the last frame is
  /// past `LATEST_SECONDS`.
  pub(crate) fn new(sequence: RenderSequenceCapture, events: Sender<SequenceEvent>) -> XrfResult<Self> {
    if !(1..=Self::MOST_FRAMES).contains(&sequence.frames) || sequence.warm_up_frames > Self::MOST_FRAMES {
      return Err(XrfError::invalid(format!(
        "A sequence reads back 1 to {} frames after a warm-up of at most as many, not {} after {}",
        Self::MOST_FRAMES,
        sequence.frames,
        sequence.warm_up_frames
      )));
    }

    if sequence
      .temporal_samples
      .is_some_and(|samples| !(1..=Self::MOST_SAMPLES).contains(&samples))
    {
      return Err(XrfError::invalid(format!(
        "A reference sequence draws each frame at 1 to {} samples",
        Self::MOST_SAMPLES
      )));
    }

    if !(sequence.step.is_finite() && sequence.step > 0.0 && sequence.at.is_finite() && sequence.at >= 0.0) {
      return Err(XrfError::invalid(format!(
        "A sequence steps by a positive time from one of the scene's, not {} from {}",
        sequence.step, sequence.at
      )));
    }

    let last: f64 = Self::get_seconds(&sequence, sequence.warm_up_frames + sequence.frames - 1);

    if last > Self::LATEST_SECONDS {
      return Err(XrfError::invalid(format!(
        "A sequence draws its frames within the scene's first {} s, not up to {last} s",
        Self::LATEST_SECONDS
      )));
    }

    Ok(Self {
      sequence,
      stage: SequenceStage::Drawing { frame: 0, sample: 0 },
      in_flight: Vec::new(),
      events,
      is_ended: false,
    })
  }

  /// Returns whether a frame is drawn this turn.
  ///
  /// While `MOST_IN_FLIGHT` frames are being read back the viewport draws nothing and the clock is held.
  pub(crate) fn is_drawing(&self) -> bool {
    !self.is_ended && matches!(self.stage, SequenceStage::Drawing { .. }) && self.in_flight.len() < Self::MOST_IN_FLIGHT
  }

  /// Returns whether this turn draws the first frame, which resets the view's history.
  pub(crate) fn is_starting(&self) -> bool {
    self.is_drawing() && self.stage == SequenceStage::Drawing { frame: 0, sample: 0 }
  }

  /// Returns the sample to draw and the samples per frame of a reference, or `None` for a sequence the view resolves
  /// itself.
  ///
  /// Warm-up frames are drawn at the first sample only.
  pub(crate) fn get_reference(&self) -> Option<(u32, u32)> {
    match (self.stage, self.sequence.temporal_samples) {
      (SequenceStage::Drawing { sample, .. }, Some(samples)) => Some((sample, samples)),
      _ => None,
    }
  }

  /// Returns this turn's scene time, counted from when the level began opening, or `None` once all frames are drawn.
  ///
  /// It advances one step per drawn frame, and stays the same over a frame's samples and while waiting.
  pub(crate) fn get_time(&self) -> Option<Duration> {
    let SequenceStage::Drawing { frame, .. } = self.stage else {
      return None;
    };

    Duration::try_from_secs_f64(Self::get_seconds(&self.sequence, frame)).ok()
  }

  /// Returns the scene time of `frame` in seconds, counting warm-up frames.
  fn get_seconds(sequence: &RenderSequenceCapture, frame: u32) -> f64 {
    sequence.at + f64::from(frame) * f64::from(sequence.step)
  }

  /// Returns the frame to read back this turn, or `None` during warm-up.
  pub(crate) fn get_kept_frame(&self) -> Option<SequenceFrame> {
    let SequenceStage::Drawing { frame, sample } = self.stage else {
      return None;
    };
    let index: u32 = frame.checked_sub(self.sequence.warm_up_frames)?;

    Some(SequenceFrame {
      index,
      sample: self.sequence.temporal_samples.map(|_| sample),
      time: self.get_time()?.as_secs_f64(),
    })
  }

  /// Ends the drawn frame, taking its copy in `kept`, and moves to the next sample, the next frame or the last
  /// readbacks.
  ///
  /// The sequence stops when a frame to read back was not copied, since the result would have a gap.
  pub(crate) fn advance(&mut self, kept: Option<SequenceShot>) {
    let SequenceStage::Drawing { frame, sample } = self.stage else {
      return;
    };

    if self.get_kept_frame().is_some() {
      match kept.filter(SequenceShot::is_recorded) {
        Some(shot) => {
          shot.request();
          self.in_flight.push(shot);
        }
        None => {
          return self.stop(XrfError::internal(format!(
            "Sequence frame {} was drawn but not copied out",
            frame - self.sequence.warm_up_frames
          )));
        }
      }
    }

    let samples: u32 = match self.sequence.temporal_samples {
      Some(samples) if frame >= self.sequence.warm_up_frames => samples,
      _ => 1,
    };

    self.stage = if sample + 1 < samples {
      SequenceStage::Drawing {
        frame,
        sample: sample + 1,
      }
    } else if frame + 1 < self.sequence.warm_up_frames + self.sequence.frames {
      SequenceStage::Drawing {
        frame: frame + 1,
        sample: 0,
      }
    } else {
      SequenceStage::Reading
    };
  }

  /// Sends the caller each frame read back, and the end once all are.
  pub(crate) fn poll(&mut self) {
    for shot in std::mem::take(&mut self.in_flight) {
      match shot.take() {
        Some(Ok(event)) => self.send(event),
        Some(Err(error)) => return self.stop(error),
        None => self.in_flight.push(shot),
      }
    }

    if self.stage == SequenceStage::Reading && self.in_flight.is_empty() && !self.is_ended {
      self.is_ended = true;
      self.send(SequenceEvent::Finished);
    }
  }

  /// Stops the sequence and sends the caller `error`; nothing more is drawn or read back.
  pub(crate) fn stop(&mut self, error: XrfError) {
    if !self.is_ended {
      self.is_ended = true;
      self.in_flight.clear();
      let _ = self.events.send(SequenceEvent::Stopped { error });
    }
  }

  /// Returns whether the sequence finished or stopped.
  pub(crate) fn is_ended(&self) -> bool {
    self.is_ended
  }

  /// Sends `event` to the caller, ending the sequence when the receiver is gone.
  fn send(&mut self, event: SequenceEvent) {
    if self.events.send(event).is_err() {
      self.is_ended = true;
      self.in_flight.clear();
    }
  }
}
