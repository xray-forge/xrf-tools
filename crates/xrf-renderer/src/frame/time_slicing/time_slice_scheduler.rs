use xrf_renderer_contract::RENDER_DEFAULT_TIME_SLICE_BUDGET;
use xrf_renderer_core::GraphTaggedTime;

use crate::frame::time_slicing::time_slice_costs::TimeSliceCosts;
use crate::frame::time_slicing::time_slice_grant::TimeSliceGrant;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_offer::TimeSliceOffer;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::frame::timing::span::frame_span::FrameSpan;

/// Grants the time-sliced and streaming work of every view and scene against one GPU budget, so each frame carries a
/// similar share: owners offer due jobs, the scheduler grants, owners do what was granted.
///
/// A frame decides in rounds sharing the budget: streaming as scenes take their updates, then draws once every view
/// prepared. Grant order: jobs due now, whatever they cost, spending the budget so work that may wait fills only what
/// they leave; then one a frame regardless of budget: the nearest to its hard deadline where hard deadlines crowd,
/// more of them ahead than there are frames to take one each, else the one longest past its wait, unless due-now work
/// already spent the budget and it is only just past, so two large draws do not share a frame; then the rest by how
/// near their wait ends while they fit. A job offered in parts is granted as many as fit, and the one taken regardless
/// at least its least, so work larger than what is left of a frame's budget still draws some of itself there rather
/// than waiting for a frame it fits whole.
///
/// What a job costs is learned from the frames read back (`TimeSliceCosts`).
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
  /// Whether this frame took a job over the budget.
  is_forced: bool,
  /// What the jobs cost, by which they fit the budget.
  costs: TimeSliceCosts,
  /// Milliseconds this frame's grants of what may wait cost, and of what must draw.
  spent: f32,
  now_spent: f32,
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
    }
  }

  /// Starts a frame's offers with `budget` milliseconds for the work drawn once in so many frames, learning first from
  /// the passes the timer read back since the last frame, and from the GPU's milliseconds on each frame read back
  /// (`spans`, by the frame's tag) where its passes were not timed. What is offered next is the scenes' own until a
  /// view is named.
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

  /// Decides the offers since the last round: every one that must be done, then the one nearest its hard deadline where
  /// those crowd, or else the one most overdue unless the frame took one over the budget already (one only just at its
  /// deadline waits a frame where what must draw spent the budget), then the rest most urgent first while they fit what
  /// is left of the budget; a job in parts as many of them as fit.
  pub(crate) fn grant(&mut self) {
    // What a part of each job costs.
    let costs: Vec<f32> = self
      .offers
      .iter()
      .map(|offer| self.costs.get_cost(&offer.job) / offer.job.parts as f32)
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

    // One that is only late may be later still, while hard deadlines left to crowd are all met on one frame.
    let forced: Option<usize> = self.find_crowded(&open).or(overdue);

    if let Some(index) = forced {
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

    self.costs.note_grants(
      self.frame,
      self.offers[self.decided..].iter().filter_map(TimeSliceGrant::of),
    );
    self.decided = self.offers.len();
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

  /// Counts a job offered this frame as having drawn `units`, where its owner's work comes in pieces of their own size
  /// and drew more or less than the parts it was granted: the frame's spend, and what the job's cost is learned from,
  /// follow the work done rather than the grant.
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

  /// The offer of `open` nearest its hard deadline, where those crowd: more of them fall within some frames ahead than
  /// those frames could take one each, so with none taken this frame two would have to share one.
  fn find_crowded(&self, open: &[usize]) -> Option<usize> {
    let mut deadlines: Vec<(u32, usize)> = open
      .iter()
      .filter(|index| !self.offers[**index].job.is_now())
      .filter_map(|index| Some((self.offers[*index].job.hard_deadline?, *index)))
      .collect();

    deadlines.sort_unstable();

    deadlines
      .iter()
      .zip(1_u32..)
      .any(|((frames, _), count)| count > *frames)
      .then(|| deadlines[0].1)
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

  /// Milliseconds a job costs, as learned.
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
