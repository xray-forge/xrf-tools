use std::sync::mpsc::Sender;
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};

use crate::capture::sequence::sequence_event::SequenceEvent;
use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::contract::capture::render_sequence_capture::RenderSequenceCapture;

/// Where a sequence stands: drawing one of its frames, the warm-up's counted, at one of its samples; or waiting for the
/// last frames back.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SequenceStage {
  Drawing { frame: u32, sample: u32 },
  Reading,
}

/// A sequence drawn in a viewport through its own view, at times of its own that every scene and the world follow while
/// it draws: the frames' clock goes back to its own time once the last frame is drawn.
///
/// Public for [`Self::MOST_SAMPLES`], which a writer summing a reference's samples sizes its counts by.
pub struct SequenceJob {
  sequence: RenderSequenceCapture,
  stage: SequenceStage,
  /// The frames copied out and on their way back.
  in_flight: Vec<SequenceShot>,
  events: Sender<SequenceEvent>,
  is_ended: bool,
}

impl SequenceJob {
  /// Frames a sequence reads back at most, and samples a reference draws each at.
  pub(crate) const MOST_FRAMES: u32 = 480;
  pub const MOST_SAMPLES: u32 = 256;
  /// Latest scene second a sequence frame may be drawn at: a year, past any open level and well within the platform
  /// clock.
  pub(crate) const LATEST_SECONDS: f64 = 365.0 * 24.0 * 3600.0;

  /// Frames on their way back at most: the next waits, its clock held, rather than hold more of them.
  const MOST_IN_FLIGHT: usize = 8;

  /// Validates a sequence.
  ///
  /// # Errors
  ///
  /// Returns an error when frames or warm-up are outside `1..=MOST_FRAMES` (warm-up may be zero), samples outside
  /// `1..=MOST_SAMPLES`, the step not positive, the start negative or not finite, or the last frame past
  /// `LATEST_SECONDS`.
  pub(crate) fn new(sequence: RenderSequenceCapture, events: Sender<SequenceEvent>) -> XrfResult<Self> {
    if !(1..=Self::MOST_FRAMES).contains(&sequence.frames) || sequence.warm_up_frames > Self::MOST_FRAMES {
      return Err(XrfError::new_invalid_error(format!(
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
      return Err(XrfError::new_invalid_error(format!(
        "A reference sequence draws each frame at 1 to {} samples",
        Self::MOST_SAMPLES
      )));
    }

    if !(sequence.step.is_finite() && sequence.step > 0.0 && sequence.at.is_finite() && sequence.at >= 0.0) {
      return Err(XrfError::new_invalid_error(format!(
        "A sequence steps by a positive time from one of the scene's, not {} from {}",
        sequence.step, sequence.at
      )));
    }

    let last: f64 = Self::get_seconds(&sequence, sequence.warm_up_frames + sequence.frames - 1);

    if last > Self::LATEST_SECONDS {
      return Err(XrfError::new_invalid_error(format!(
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

  /// Whether it draws a frame this turn: it waits, its clock held and its viewport drawing nothing, while
  /// `MOST_IN_FLIGHT` frames are on their way back.
  pub(crate) fn is_drawing(&self) -> bool {
    !self.is_ended && matches!(self.stage, SequenceStage::Drawing { .. }) && self.in_flight.len() < Self::MOST_IN_FLIGHT
  }

  /// Whether this turn's frame is its first, which restarts what its view carries from frame to frame.
  pub(crate) fn is_starting(&self) -> bool {
    self.is_drawing() && self.stage == SequenceStage::Drawing { frame: 0, sample: 0 }
  }

  /// The sample a reference draws this turn's frame at and its samples, the warm-up's at its first; none for a sequence
  /// the view resolves.
  pub(crate) fn get_reference(&self) -> Option<(u32, u32)> {
    match (self.stage, self.sequence.temporal_samples) {
      (SequenceStage::Drawing { sample, .. }, Some(samples)) => Some((sample, samples)),
      _ => None,
    }
  }

  /// The scene's time its frame this turn is drawn at, since its level began opening: a step after the sequence's start
  /// a frame, the same over a frame's samples and while it waits, as it moves on only with a frame drawn. None once it
  /// reads its last frames back, the frames' own clock taking over.
  pub(crate) fn get_time(&self) -> Option<Duration> {
    let SequenceStage::Drawing { frame, .. } = self.stage else {
      return None;
    };

    Duration::try_from_secs_f64(Self::get_seconds(&self.sequence, frame)).ok()
  }

  /// Scene seconds of `sequence`'s frame `frame`, counting warm-up frames.
  fn get_seconds(sequence: &RenderSequenceCapture, frame: u32) -> f64 {
    sequence.at + f64::from(frame) * f64::from(sequence.step)
  }

  /// Which of its frames read back this turn's is, with its sample and the scene's seconds, none for a warm-up's.
  pub(crate) fn get_kept_frame(&self) -> Option<(u32, Option<u32>, f64)> {
    let SequenceStage::Drawing { frame, sample } = self.stage else {
      return None;
    };
    let index: u32 = frame.checked_sub(self.sequence.warm_up_frames)?;

    Some((
      index,
      self.sequence.temporal_samples.map(|_| sample),
      self.get_time()?.as_secs_f64(),
    ))
  }

  /// Ends the frame drawn this turn, with `kept` the copy of it read back, and moves on to its next sample, its next
  /// frame or its last frames' return. A frame read back whose copy was not recorded stops it, as the frames it reads
  /// back would no longer follow one another.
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
          return self.stop(XrfError::new_unexpected_error(format!(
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

  /// Tells the caller of the frames come back since, and of its end once every frame is back.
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

  /// Stops it, telling the caller why; nothing more is drawn or read back.
  pub(crate) fn stop(&mut self, error: XrfError) {
    if !self.is_ended {
      self.is_ended = true;
      self.in_flight.clear();
      let _ = self.events.send(SequenceEvent::Stopped { error });
    }
  }

  /// Whether it finished or stopped, so its viewport draws on its own clock again.
  pub(crate) fn is_ended(&self) -> bool {
    self.is_ended
  }

  /// Tells the caller; a caller gone ends it, as nothing would hear what it draws.
  fn send(&mut self, event: SequenceEvent) {
    if self.events.send(event).is_err() {
      self.is_ended = true;
      self.in_flight.clear();
    }
  }
}
