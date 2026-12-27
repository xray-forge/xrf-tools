use xrf_renderer_contract::RENDER_DEFAULT_TIME_SLICE_BUDGET;
use xrf_renderer_core::GraphTaggedTime;

use crate::frame::time_slicing::time_slice_costs::TimeSliceCosts;
use crate::frame::time_slicing::time_slice_grant::TimeSliceGrant;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_offer::TimeSliceOffer;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::frame::timing::span::frame_span::FrameSpan;

/// Grants the deferrable and streaming work of all views and scenes within one GPU budget per frame, so every frame
/// carries a similar load.
///
/// Owners offer jobs, the scheduler grants them, and the owners draw what was granted. A frame has several rounds that
/// share the budget: streaming as scenes take their updates, then draws once all views are prepared. Each round grants,
/// in order:
/// - all jobs due now, whatever they cost;
/// - one job regardless of the budget: the nearest to its hard deadline when hard deadlines crowd or it would meet the
///   next frame's due-now work, otherwise the longest overdue;
/// - the remaining jobs by urgency, while they fit the budget.
///
/// Hard deadlines crowd when more of them fall within the coming frames than one per frame could meet. A draw larger
/// than the budget fits no frame and waits until it must be drawn, so it is taken a frame early where the next one is
/// expected to carry more due-now work than this one (`expect_next`). An overdue job is taken over the budget once per
/// frame, and one only just due waits when due-now work has already spent the budget. A divisible job gets as many
/// parts as fit, and at least its minimum when taken regardless.
pub(crate) struct TimeSliceScheduler {
  /// Milliseconds of GPU time for this frame's deferrable work.
  budget: f32,
  /// Number of frames begun, which tags the GPU times.
  frame: u64,
  /// Owner of the jobs offered next.
  owner: TimeSliceOwner,
  /// This frame's offers; those before `decided` were decided in an earlier round.
  offers: Vec<TimeSliceOffer>,
  decided: usize,
  /// Whether a job was already taken over the budget this frame.
  is_forced: bool,
  /// Learned costs of the jobs.
  costs: TimeSliceCosts,
  /// Estimated milliseconds granted this frame to deferrable work, and to work that must draw.
  spent: f32,
  now_spent: f32,
  /// Estimated milliseconds of the work announced to be due now on the next frame.
  expected_next: f32,
}

impl TimeSliceScheduler {
  pub(crate) fn new() -> Self {
    Self {
      budget: RENDER_DEFAULT_TIME_SLICE_BUDGET,
      frame: 0,
      owner: TimeSliceOwner::Scenes,
      offers: Vec::new(),
      decided: 0,
      is_forced: false,
      costs: TimeSliceCosts::default(),
      spent: 0.0,
      now_spent: 0.0,
      expected_next: 0.0,
    }
  }

  /// Begins a frame with `budget` milliseconds for deferrable work and learns costs from the times read back.
  ///
  /// `times` holds pass times and `spans` whole-frame times, used for frames whose passes were not timed. Offers belong
  /// to the scenes until `set_owner` names a view.
  pub(crate) fn begin(&mut self, budget: f32, times: &[GraphTaggedTime], spans: &[FrameSpan]) {
    self.costs.learn(times);
    self.costs.fit(times, spans);
    self.budget = budget.max(0.0);
    self.frame += 1;
    self.owner = TimeSliceOwner::Scenes;
    self.offers.clear();
    self.decided = 0;
    self.is_forced = false;
    self.spent = 0.0;
    self.now_spent = 0.0;
    self.expected_next = 0.0;
  }

  /// Returns the number of the current frame, which tags its GPU times.
  pub(crate) fn get_frame(&self) -> u64 {
    self.frame
  }

  /// Returns the estimated milliseconds granted this frame to deferrable work and to work that must draw.
  #[cfg(test)]
  pub(crate) fn get_spent(&self) -> (f32, f32) {
    (self.spent, self.now_spent)
  }

  /// Sets the owner of the jobs offered from now on.
  pub(crate) fn set_owner(&mut self, owner: TimeSliceOwner) {
    self.owner = owner;
  }

  /// Offers a job for this frame, to be decided by `grant`.
  pub(crate) fn offer(&mut self, job: TimeSliceJob) -> TimeSliceTicket {
    self.offer_waited(job, 0)
  }

  /// Offers a job that has already `waited` that many frames.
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

  /// Announces a `job` expected to be due now on the next frame, for `grant` to keep other large draws off it.
  pub(crate) fn expect_next(&mut self, job: &TimeSliceJob) {
    self.expected_next += self.costs.get_cost(job);
  }

  /// Withdraws everything `owner` offered this frame.
  pub(crate) fn withdraw(&mut self, owner: TimeSliceOwner) {
    for offer in self.offers.iter_mut().filter(|offer| offer.owner == owner) {
      offer.is_withdrawn = true;
      offer.granted = 0;
    }
  }

  /// Decides the offers made since the last round, in the order described on `TimeSliceScheduler`.
  pub(crate) fn grant(&mut self) {
    // Cost of one part of each job.
    let costs: Vec<f32> = self
      .offers
      .iter()
      .map(|offer| self.costs.get_cost(&offer.job) / offer.job.parts as f32)
      .collect();
    let open: Vec<usize> = (self.decided..self.offers.len())
      .filter(|index| !self.offers[*index].is_withdrawn)
      .collect();

    // Work that must draw is granted at any cost; it is not what the budget evens out.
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

    // When must-draw work has spent the budget, a job only just at its deadline waits one frame, but no longer.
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

    // A hard deadline goes first, since an overdue job may be later still.
    let forced: Option<usize> = self.find_deadline(&open).or(overdue);

    if let Some(index) = forced {
      let job: &TimeSliceJob = &self.offers[index].job;
      let fitting: u32 = self.count_fitting(job.parts, costs[index]);
      let parts: u32 = fitting.max(job.parts_least);

      self.offers[index].granted = parts;
      self.spent += costs[index] * parts as f32;
      // A job that fits the budget does not use up the frame's one turn over it. Streaming, which is overdue for as
      // long as it runs, would otherwise block every late draw.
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

    self.costs.note_grants(
      self.frame,
      self.offers[self.decided..].iter().filter_map(TimeSliceGrant::of),
    );
    self.decided = self.offers.len();
  }

  /// Returns whether an offered job was granted, in whole or in part.
  pub(crate) fn is_granted(&self, ticket: TimeSliceTicket) -> bool {
    self.get_granted_parts(ticket) > 0
  }

  /// Returns the granted parts of a job offered this frame, zero when none were.
  pub(crate) fn get_granted_parts(&self, ticket: TimeSliceTicket) -> u32 {
    if ticket.frame != self.frame {
      return 0;
    }

    self.offers.get(ticket.index).map_or(0, |offer| offer.granted)
  }

  /// Corrects a granted job to the `units` it actually drew, when the owner's work does not split into equal parts.
  ///
  /// Both the frame's spent time and the learned cost follow the corrected amount.
  pub(crate) fn settle(&mut self, ticket: TimeSliceTicket, units: f32) {
    if ticket.frame != self.frame {
      return;
    }

    let Some(offer) = self.offers.get(ticket.index) else {
      return;
    };
    let job: TimeSliceJob = offer.job;
    let granted: f32 = job.units * offer.granted as f32 / job.parts as f32;
    let change: f32 = units - granted;

    if change == 0.0 || job.units <= 0.0 {
      return;
    }

    let cost: f32 = change * self.costs.get_cost(&job) / job.units;

    match job.is_now() {
      true => self.now_spent += cost,
      false => self.spent += cost,
    }

    self.costs.settle(self.frame, &job, change);
  }

  /// Returns the offer nearest its hard deadline when deadlines crowd, meaning that more of them fall within some
  /// number of frames than one per frame could meet, or when it falls on a next frame expected to be the heavier.
  fn find_deadline(&self, open: &[usize]) -> Option<usize> {
    let is_next_heavier: bool = !self.is_forced && self.expected_next > self.now_spent;
    let mut deadlines: Vec<(u32, usize)> = open
      .iter()
      .filter(|index| !self.offers[**index].job.is_now())
      .filter_map(|index| Some((self.offers[*index].job.hard_deadline?, *index)))
      .collect();

    deadlines.sort_unstable();

    let is_crowded: bool = deadlines
      .iter()
      .zip(1_u32..)
      .any(|((frames, _), count)| count > *frames);

    deadlines
      .first()
      .filter(|(frames, _)| is_crowded || is_next_heavier && *frames <= 1)
      .map(|(_, index)| *index)
  }

  /// Returns how many of `parts`, at `cost` milliseconds each, fit the remaining budget.
  fn count_fitting(&self, parts: u32, cost: f32) -> u32 {
    let left: f32 = self.budget - self.spent - self.now_spent;

    if left < 0.0 {
      0
    } else if cost <= 0.0 {
      parts
    } else {
      // The tolerance keeps a part that only just fits from being lost to rounding.
      ((left / cost + 1e-4).floor() as u32).min(parts)
    }
  }

  /// Returns a job's estimated milliseconds.
  #[cfg(test)]
  pub(crate) fn get_cost(&self, job: &TimeSliceJob) -> f32 {
    self.costs.get_cost(job)
  }
}

impl Default for TimeSliceScheduler {
  fn default() -> Self {
    Self::new()
  }
}
