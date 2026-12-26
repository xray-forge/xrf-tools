use xrf_collections::{HashMap, VecDeque};
use xrf_renderer_core::GraphTaggedTime;

use crate::frame::time_slicing::time_slice_grant::TimeSliceGrant;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::timing::span::frame_span::FrameSpan;

/// Learned GPU cost of time-sliced jobs, as a rate per unit.
///
/// The rate comes from timed passes where available, otherwise from a fit of whole-frame GPU times to each frame's
/// grants, and otherwise from the job's seed.
#[derive(Default)]
pub(crate) struct TimeSliceCosts {
  /// Learned milliseconds per unit, keyed by a job's first pass.
  rates: HashMap<&'static str, f32>,
  /// Typical units a job draws, keyed by its first pass, used as the weight in the fit.
  typical_units: HashMap<&'static str, f32>,
  /// Fitted GPU milliseconds of a frame apart from its grants.
  baseline: Option<f32>,
  /// Grants of recent frames, oldest first, matched with their times once read back.
  granted: VecDeque<GrantedFrame>,
}

/// Grants of one frame, merged per first pass.
struct GrantedFrame {
  /// Frame number, the tag of its GPU times.
  tag: u64,
  grants: Vec<TimeSliceGrant>,
}

/// Granted job with its weight in the fit.
struct WeighedGrant {
  key: &'static str,
  /// Granted units relative to the typical units.
  share: f32,
  /// Estimated milliseconds of a typical draw.
  draw: f32,
  typical_units: f32,
}

impl TimeSliceCosts {
  /// Frames of grants kept, since GPU times arrive a few frames late.
  const KEPT_FRAMES: usize = 8;
  /// Weight of one measurement in the learned cost.
  const LEARNING: f32 = 0.25;
  /// Step of the fit per frame, for a normalised least-mean-squares update.
  const FIT_STEP: f32 = 0.2;
  /// Weight of one frame in a job's typical units.
  const UNITS_STEP: f32 = 0.1;

  /// Returns a job's estimated milliseconds: its units times the learned rate, or its seed rate before one is learned.
  pub(crate) fn get_cost(&self, job: &TimeSliceJob) -> f32 {
    let rate: f32 = job
      .passes
      .first()
      .and_then(|pass| self.rates.get(pass))
      .copied()
      .unwrap_or(job.seed);

    job.units * rate
  }

  /// Records the grants of one round of the frame `tag`, adding to its earlier rounds.
  pub(crate) fn note_grants(&mut self, tag: u64, grants: impl Iterator<Item = TimeSliceGrant>) {
    if self.granted.back().is_none_or(|frame| frame.tag != tag) {
      self.granted.push_back(GrantedFrame {
        tag,
        grants: Vec::new(),
      });
    }

    if let Some(frame) = self.granted.back_mut() {
      for grant in grants {
        match frame.grants.iter_mut().find(|noted| noted.key == grant.key) {
          Some(noted) => noted.units += grant.units,
          None => frame.grants.push(grant),
        }
      }
    }

    while self.granted.len() > Self::KEPT_FRAMES {
      self.granted.pop_front();
    }
  }

  /// Adjusts the units recorded for `job` in the frame `tag` by `change`, when it drew more or less than granted.
  pub(crate) fn settle(&mut self, tag: u64, job: &TimeSliceJob, change: f32) {
    let Some(key) = job.passes.first() else {
      return;
    };
    let Some(frame) = self.granted.iter_mut().rev().find(|frame| frame.tag == tag) else {
      return;
    };

    match frame.grants.iter_mut().find(|grant| grant.key == *key) {
      Some(grant) => grant.units = (grant.units + change).max(0.0),
      None if change > 0.0 => frame.grants.push(TimeSliceGrant {
        key,
        passes: job.passes,
        units: change,
        seed: job.seed,
      }),
      None => {}
    }
  }

  /// Updates the learned rates from the pass times read back.
  ///
  /// The time of a merged pass counts only when all passes merged into it belong to the job.
  pub(crate) fn learn(&mut self, times: &[GraphTaggedTime]) {
    for GrantedFrame { tag, grants } in &self.granted {
      for grant in grants.iter().filter(|grant| grant.units > 0.0) {
        let measured: Vec<f32> = times
          .iter()
          .filter(|time| time.tag == *tag && time.passes.iter().all(|part| grant.passes.contains(part)))
          .map(|time| time.gpu_time)
          .collect();

        if measured.is_empty() {
          continue;
        }

        let rate: f32 = measured.iter().sum::<f32>() / grant.units;
        let learned: &mut f32 = self.rates.entry(grant.key).or_insert(rate);

        *learned += (rate - *learned) * Self::LEARNING;
      }
    }
  }

  /// Fits job costs to the GPU times of whole frames in `spans`, skipping frames whose passes were timed in `times`.
  ///
  /// A frame's time is modelled as a baseline plus its jobs' costs, each weighted by its units relative to the typical
  /// ones. The error updates the baseline and the granted jobs by a normalised least-mean-squares step, so jobs always
  /// granted together share it.
  pub(crate) fn fit(&mut self, times: &[GraphTaggedTime], spans: &[FrameSpan]) {
    for span in spans
      .iter()
      .filter(|span| !times.iter().any(|time| time.tag == span.tag))
    {
      let Some(frame) = self.granted.iter().find(|frame| frame.tag == span.tag) else {
        continue;
      };
      let weighed: Vec<WeighedGrant> = frame
        .grants
        .iter()
        .filter(|grant| grant.units > 0.0)
        .map(|grant| {
          let typical_units: f32 = *self
            .typical_units
            .entry(grant.key)
            .and_modify(|typical| *typical += (grant.units - *typical) * Self::UNITS_STEP)
            .or_insert(grant.units);
          let rate: f32 = self.rates.get(grant.key).copied().unwrap_or(grant.seed);

          WeighedGrant {
            key: grant.key,
            share: grant.units / typical_units,
            draw: rate * typical_units,
            typical_units,
          }
        })
        .collect();
      let predicted: f32 = weighed.iter().map(|job| job.share * job.draw).sum();
      let baseline: f32 = *self.baseline.get_or_insert(span.gpu - predicted);
      let error: f32 = span.gpu - baseline - predicted;
      let norm: f32 = 1.0 + weighed.iter().map(|job| job.share * job.share).sum::<f32>();

      self.baseline = Some(baseline + Self::FIT_STEP * error / norm);

      for job in weighed {
        let fitted: f32 = (job.draw + Self::FIT_STEP * error * job.share / norm).max(0.0);

        self.rates.insert(job.key, fitted / job.typical_units);
      }
    }
  }
}
