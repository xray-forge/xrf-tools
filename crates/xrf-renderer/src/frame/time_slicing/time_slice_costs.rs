use std::collections::VecDeque;

use xrf_collections::HashMap;
use xrf_renderer_core::GraphTaggedTime;

use crate::frame::time_slicing::time_slice_grant::TimeSliceGrant;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::timing::span::frame_span::FrameSpan;

/// What time-sliced jobs cost the GPU, learned from the frames read back: a job's units times the last cost a unit, from
/// the timer where its passes are timed, else fitted from the frames' GPU times over each frame's grants, else its
/// seed.
#[derive(Default)]
pub(crate) struct TimeSliceCosts {
  /// Milliseconds a unit costs, by a job's first pass, as measured.
  rates: HashMap<&'static str, f32>,
  /// The units a job draws as a rule, by its first pass, which the fit to the frames' GPU times weighs it by.
  typical_units: HashMap<&'static str, f32>,
  /// Milliseconds the GPU spends on a frame apart from what it was granted, as the fit finds it.
  baseline: Option<f32>,
  /// The recent frames' grants, oldest first, for their times to be read against.
  granted: VecDeque<GrantedFrame>,
}

/// What one frame was granted, the jobs a pass names together.
struct GrantedFrame {
  /// The frame, as the timed frames are tagged.
  tag: u64,
  grants: Vec<TimeSliceGrant>,
}

/// A granted job as the fit weighs it.
struct WeighedGrant {
  key: &'static str,
  /// Its units against its typical ones.
  share: f32,
  /// Milliseconds its typical draw costs.
  draw: f32,
  typical_units: f32,
}

impl TimeSliceCosts {
  /// Frames whose grants are kept, the timer reading a frame back a few frames late.
  const KEPT_FRAMES: usize = 8;
  /// How far one measurement moves a learned cost.
  const LEARNING: f32 = 0.25;
  /// How far one frame's GPU time moves the fit's costs and baseline: a normalised least-mean-squares step.
  const FIT_STEP: f32 = 0.2;
  /// How far one frame moves a job's typical units.
  const UNITS_STEP: f32 = 0.1;

  /// Milliseconds a job costs: its units at what a unit of its passes last cost, or at its seed before any was
  /// measured.
  pub(crate) fn get_cost(&self, job: &TimeSliceJob) -> f32 {
    let rate: f32 = job
      .passes
      .first()
      .and_then(|pass| self.rates.get(pass))
      .copied()
      .unwrap_or(job.seed);

    job.units * rate
  }

  /// Notes what a round of the frame `tag` was granted, beside what its rounds before were.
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

  /// Corrects the units the frame `tag` noted `job` drawing by `change`, where it drew more or less than granted.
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

  /// Moves each job's cost towards what its passes cost a unit in each frame the timer read back (`times`): a pass the
  /// graph merged with others counts where every one merged is the job's own.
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

  /// Fits each granted job's cost to the GPU's milliseconds on the frames read back (`spans`) whose passes were not
  /// timed (`times`): a frame's time is its baseline and its jobs' costs, each job weighed by its units against its
  /// typical ones, and each frame's error moves the baseline and the costs of the jobs it was granted by a normalised
  /// least-mean-squares step. Jobs granted together share the error until they are granted apart.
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
