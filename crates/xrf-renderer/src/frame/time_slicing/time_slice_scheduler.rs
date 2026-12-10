use std::collections::VecDeque;

use xrf_collections::HashMap;
use xrf_renderer_core::GraphTaggedTime;

use crate::contract::settings::render_settings::RENDER_DEFAULT_TIME_SLICE_BUDGET;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_offer::TimeSliceOffer;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::frame::timing::span::frame_span::FrameSpan;

/// What a frame was granted: each job's passes, the units it drew and what a unit cost before any was learned.
type FrameGrants = Vec<(&'static [&'static str], f32, f32)>;

/// Grants the time-sliced and streaming work of every view and scene against one GPU budget, so each frame carries a
/// similar share: owners offer due jobs, the scheduler grants, owners do what was granted.
///
/// A frame decides in rounds sharing the budget: streaming as scenes take their updates, then draws once every view
/// prepared. Grant order: jobs due now, whatever they cost, spending the budget so work that may wait fills only what
/// they leave; then the one longest past its deadline, one a frame
/// regardless of budget, unless due-now work already spent the budget and it is only just at its deadline, so two
/// large draws do not share a frame; then the rest by nearest deadline while they fit. A job offered in parts is
/// granted as many as fit, and the one past its deadline at least its least, so work larger than what is left of a
/// frame's budget still draws some of itself there rather than waiting for a frame it fits whole.
///
/// A job's cost is its units times the last cost per unit: from the timer where its passes are timed, else fitted from
/// frame GPU times over each frame's grants, else its seed.
pub(crate) struct TimeSliceScheduler {
  /// Milliseconds of GPU time a frame's work that may wait fills.
  budget: f32,
  /// Frames begun, which tags the timed frames.
  frame: u64,
  /// Who offers what is offered next.
  owner: TimeSliceOwner,
  /// This frame's offers, by their owner, whether withdrawn and whether granted; those before `decided` were decided by
  /// an earlier round.
  offers: Vec<TimeSliceOffer>,
  decided: usize,
  /// Whether this frame took a job past its deadline over the budget.
  is_forced: bool,
  /// Milliseconds a unit costs, by a job's first pass, as measured.
  rates: HashMap<&'static str, f32>,
  /// The units a job draws as a rule, by its first pass, which the fit to the frames' GPU times weighs it by.
  typical_units: HashMap<&'static str, f32>,
  /// Milliseconds the GPU spends on a frame apart from what it was granted, as the fit finds it.
  baseline: Option<f32>,
  /// What each recent frame was granted, by the jobs' passes and units, for the timer to measure.
  granted: VecDeque<(u64, FrameGrants)>,
  /// Milliseconds this frame's grants of what may wait cost, and of what must draw.
  spent: f32,
  now_spent: f32,
}

impl TimeSliceScheduler {
  /// Frames whose grants are kept for the timer, which reads a frame back a few frames late.
  const KEPT_FRAMES: usize = 8;
  /// How far one measurement moves a learned cost.
  const LEARNING: f32 = 0.25;
  /// How far one frame's GPU time moves the fit's costs and baseline: a normalised least-mean-squares step.
  const FIT_STEP: f32 = 0.2;
  /// How far one frame moves a job's typical units.
  const UNITS_STEP: f32 = 0.1;

  pub(crate) fn new() -> Self {
    Self {
      budget: RENDER_DEFAULT_TIME_SLICE_BUDGET,
      frame: 0,
      owner: TimeSliceOwner::Scenes,
      offers: Vec::new(),
      decided: 0,
      is_forced: false,
      rates: HashMap::new(),
      typical_units: HashMap::new(),
      baseline: None,
      granted: VecDeque::new(),
      spent: 0.0,
      now_spent: 0.0,
    }
  }

  /// Starts a frame's offers with `budget` milliseconds for the work drawn once in so many frames, learning first from
  /// the passes the timer read back since the last frame, and from the GPU's milliseconds on each frame read back
  /// (`spans`, by the frame's tag) where its passes were not timed. What is offered next is the scenes' own until a
  /// view is named.
  pub(crate) fn begin(&mut self, budget: f32, times: &[GraphTaggedTime], spans: &[FrameSpan]) {
    self.learn(times);
    self.fit(times, spans);
    self.budget = budget.max(0.0);
    self.frame += 1;
    self.owner = TimeSliceOwner::Scenes;
    self.offers.clear();
    self.decided = 0;
    self.is_forced = false;
    self.spent = 0.0;
    self.now_spent = 0.0;
  }

  /// The frame begun last, which tags it for the timer.
  pub(crate) fn get_frame(&self) -> u64 {
    self.frame
  }

  /// Milliseconds this frame's grants cost, as estimated: of what may wait, which the budget bounds, and of what must
  /// draw this frame.
  #[cfg(test)]
  pub(crate) fn get_spent(&self) -> (f32, f32) {
    (self.spent, self.now_spent)
  }

  /// Names who offers the jobs offered from now on, which `withdraw` takes back together.
  pub(crate) fn set_owner(&mut self, owner: TimeSliceOwner) {
    self.owner = owner;
  }

  /// Offers a job for this frame, granted or not once `grant` decides.
  pub(crate) fn offer(&mut self, job: TimeSliceJob) -> TimeSliceTicket {
    self.offer_waited(job, 0)
  }

  /// Offers a job that has `waited` so many frames for its draw, as its turn or its queue counts them.
  pub(crate) fn offer_waited(&mut self, job: TimeSliceJob, waited: u32) -> TimeSliceTicket {
    self.offers.push(TimeSliceOffer {
      owner: self.owner,
      job,
      waited,
      is_withdrawn: false,
      granted: 0,
    });

    TimeSliceTicket {
      frame: self.frame,
      index: self.offers.len() - 1,
    }
  }

  /// Takes back what `owner` offered this frame: a view that does not draw this frame draws none of it.
  pub(crate) fn withdraw(&mut self, owner: TimeSliceOwner) {
    for offer in self.offers.iter_mut().filter(|offer| offer.owner == owner) {
      offer.is_withdrawn = true;
      offer.granted = 0;
    }
  }

  /// Decides the offers since the last round: every one that must be done, then the one most overdue unless the frame
  /// took one over the budget already (one only just at its deadline waits a frame where what must draw spent the
  /// budget), then the rest most urgent first while they fit what is left of the budget; a job in parts as many of them
  /// as fit.
  pub(crate) fn grant(&mut self) {
    // What a part of each job costs.
    let costs: Vec<f32> = self
      .offers
      .iter()
      .map(|offer| self.get_cost(&offer.job) / offer.job.parts as f32)
      .collect();
    let open: Vec<usize> = (self.decided..self.offers.len())
      .filter(|index| !self.offers[*index].is_withdrawn)
      .collect();

    // What must draw this frame draws whatever it costs; it is steady work, not what the budget evens out.
    let now: Vec<usize> = open
      .iter()
      .copied()
      .filter(|index| self.offers[*index].job.is_now())
      .collect();

    for index in now {
      let parts: u32 = self.offers[index].job.parts;

      self.offers[index].granted = parts;
      self.now_spent += costs[index] * parts as f32;
    }

    // A frame whose must-draw work spent the budget already carries a large draw: a job just at its deadline waits for
    // the next, which no frame defers further.
    let is_heavy: bool = self.now_spent > self.budget;
    let overdue: Option<usize> = open
      .iter()
      .copied()
      .filter(|index| {
        let offer: &TimeSliceOffer = &self.offers[*index];

        !self.is_forced && offer.is_overdue() && (!is_heavy || offer.is_late())
      })
      .fold(None, |most: Option<usize>, index| {
        let past = |index: usize| self.offers[index].get_overrun();

        match most {
          Some(most) if past(most) >= past(index) => Some(most),
          _ => Some(index),
        }
      });

    if let Some(index) = overdue {
      let job: &TimeSliceJob = &self.offers[index].job;
      let fitting: u32 = self.count_fitting(job.parts, costs[index]);
      let parts: u32 = fitting.max(job.parts_least);

      self.offers[index].granted = parts;
      self.spent += costs[index] * parts as f32;
      // One that fits leaves the frame's turn over the budget to a later round: streaming, late for as long as it runs,
      // would otherwise hold every late draw off.
      self.is_forced = parts > fitting;
    }

    let mut waiting: Vec<usize> = open
      .into_iter()
      .filter(|index| self.offers[*index].granted == 0)
      .collect();

    waiting.sort_by(|a, b| self.offers[*b].get_urgency().total_cmp(&self.offers[*a].get_urgency()));

    for index in waiting {
      let parts: u32 = self.count_fitting(self.offers[index].job.parts, costs[index]);

      self.offers[index].granted = parts;
      self.spent += costs[index] * parts as f32;
    }

    let granted: FrameGrants = self.offers[self.decided..]
      .iter()
      .filter(|offer| offer.granted > 0)
      .map(|offer| {
        let job: &TimeSliceJob = &offer.job;

        (
          job.passes,
          job.units * offer.granted as f32 / job.parts as f32,
          job.seed,
        )
      })
      .collect();

    self.decided = self.offers.len();

    match self.granted.back_mut() {
      Some((frame, grants)) if *frame == self.frame => grants.extend(granted),
      _ => self.granted.push_back((self.frame, granted)),
    }

    while self.granted.len() > Self::KEPT_FRAMES {
      self.granted.pop_front();
    }
  }

  /// Whether a job offered this frame was granted, whole or some of its parts.
  pub(crate) fn is_granted(&self, ticket: TimeSliceTicket) -> bool {
    self.get_granted_parts(ticket) > 0
  }

  /// The parts of a job offered this frame that were granted; none while it is not.
  pub(crate) fn get_granted_parts(&self, ticket: TimeSliceTicket) -> u32 {
    if ticket.frame != self.frame {
      return 0;
    }

    self.offers.get(ticket.index).map_or(0, |offer| offer.granted)
  }

  /// Parts of `parts`, each costing `cost` milliseconds, that fit what is left of the budget.
  fn count_fitting(&self, parts: u32, cost: f32) -> u32 {
    let left: f32 = self.budget - self.spent - self.now_spent;

    if left < 0.0 {
      0
    } else if cost <= 0.0 {
      parts
    } else {
      // The last part that only just fits counts, against rounding in the sums.
      ((left / cost + 1e-4).floor() as u32).min(parts)
    }
  }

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

  /// Moves each job's cost towards what its passes cost a unit in each frame read back: a pass the graph merged with
  /// others counts where every one merged is the job's own.
  fn learn(&mut self, times: &[GraphTaggedTime]) {
    for (frame, granted) in &self.granted {
      let frame_times: Vec<&GraphTaggedTime> = times.iter().filter(|time| time.tag == *frame).collect();

      if frame_times.is_empty() {
        continue;
      }

      let mut jobs: Vec<(&'static [&'static str], f32)> = Vec::new();

      for (passes, units, _) in granted {
        match jobs.iter_mut().find(|(seen, _)| seen.first() == passes.first()) {
          Some((_, total)) => *total += units,
          None => jobs.push((passes, *units)),
        }
      }

      for (passes, units) in jobs {
        let Some(key) = passes.first() else {
          continue;
        };
        let measured: Vec<f32> = frame_times
          .iter()
          .filter(|time| time.passes.iter().all(|part| passes.contains(part)))
          .map(|time| time.gpu_time)
          .collect();

        if measured.is_empty() || units <= 0.0 {
          continue;
        }

        let rate: f32 = measured.iter().sum::<f32>() / units;
        let learned: &mut f32 = self.rates.entry(key).or_insert(rate);

        *learned += (rate - *learned) * Self::LEARNING;
      }
    }
  }
}

impl TimeSliceScheduler {
  /// Fits each granted job's cost to the GPU's milliseconds on the frames read back whose passes were not timed: a
  /// frame's time is its baseline and its jobs' costs, each job weighed by its units against its typical ones, and each
  /// frame's error moves the baseline and the costs of the jobs it was granted by a normalised least-mean-squares step.
  /// Jobs granted together share the error until the scheduler grants them apart.
  fn fit(&mut self, times: &[GraphTaggedTime], spans: &[FrameSpan]) {
    for &FrameSpan {
      tag: frame, gpu: span, ..
    } in spans
    {
      if times.iter().any(|time| time.tag == frame) {
        continue;
      }

      let Some((_, granted)) = self.granted.iter().find(|(tag, _)| *tag == frame) else {
        continue;
      };
      let mut jobs: Vec<(&'static str, f32, f32)> = Vec::new();

      for &(passes, units, seed) in granted {
        let Some(key) = passes.first().copied() else {
          continue;
        };

        match jobs.iter_mut().find(|(seen, ..)| *seen == key) {
          Some((_, total, _)) => *total += units,
          None => jobs.push((key, units, seed)),
        }
      }

      // Each job's units against its typical ones, and its typical draw's cost.
      let weighed: Vec<(&'static str, f32, f32, f32)> = jobs
        .iter()
        .filter(|(_, units, _)| *units > 0.0)
        .map(|&(key, units, seed)| {
          let typical: f32 = *self
            .typical_units
            .entry(key)
            .and_modify(|typical| *typical += (units - *typical) * Self::UNITS_STEP)
            .or_insert(units);
          let rate: f32 = self.rates.get(key).copied().unwrap_or(seed);

          (key, units / typical, rate * typical, typical)
        })
        .collect();
      let predicted: f32 = weighed.iter().map(|(_, share, draw, _)| share * draw).sum();
      let baseline: f32 = *self.baseline.get_or_insert(span - predicted);
      let error: f32 = span - baseline - predicted;
      let norm: f32 = 1.0 + weighed.iter().map(|(_, share, ..)| share * share).sum::<f32>();

      self.baseline = Some(baseline + Self::FIT_STEP * error / norm);

      for (key, share, draw, typical) in weighed {
        let fitted: f32 = (draw + Self::FIT_STEP * error * share / norm).max(0.0);

        self.rates.insert(key, fitted / typical);
      }
    }
  }
}

impl Default for TimeSliceScheduler {
  fn default() -> Self {
    Self::new()
  }
}
