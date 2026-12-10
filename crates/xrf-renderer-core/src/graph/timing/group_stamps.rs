use crate::graph::timing::pass_stamps::PassStamps;
use crate::graph::timing::stamp_place::StampPlace;
use crate::graph::timing::stamp_resolve::StampResolve;
use crate::graph::timing::stamped_pass::StampedPass;
use crate::graph::timing::timed_pass::TimedPass;

/// One encode group's share of a timed frame's stamps: a range of the frame's query set of its own, so the groups
/// record their stamps at once on threads of their own; the last group also resolves the frame's stamps, where they can
/// be in the submit writing them.
pub(crate) struct GroupStamps {
  place: StampPlace,
  queries: wgpu::QuerySet,
  /// The query the group's next stamp is written to.
  next: u32,
  /// The group's passes stamped so far.
  pub passes: Vec<StampedPass>,
  resolve: Option<StampResolve>,
}

impl GroupStamps {
  /// Stamps from the query `first` on, as many as `StampPlace::count_stamps` answers for the group.
  pub(crate) fn new(place: StampPlace, queries: wgpu::QuerySet, first: u32, resolve: Option<StampResolve>) -> Self {
    Self {
      place,
      queries,
      next: first,
      passes: Vec::new(),
      resolve,
    }
  }

  /// Stamps where the group's encoder starts, which its first pass is timed from.
  pub(crate) fn begin(&mut self, encoder: &mut wgpu::CommandEncoder) {
    if self.place == StampPlace::BetweenPasses {
      encoder.write_timestamp(&self.queries, self.next);
      self.next += 1;
    }
  }

  /// The stamps the render or compute pass about to open writes at its own ends; `None` where `end_pass` times it.
  pub(crate) fn begin_pass(&mut self, pass: &TimedPass) -> Option<PassStamps> {
    if self.place == StampPlace::BetweenPasses {
      return None;
    }

    let (begin, end): (u32, u32) = (self.next, self.next + 1);

    self.next += 2;
    self.passes.push(StampedPass {
      pass: pass.clone(),
      begin,
      end,
    });

    Some(PassStamps {
      queries: self.queries.clone(),
      begin,
      end,
    })
  }

  /// Stamps where the pass just recorded ends, unless it stamps its own ends.
  pub(crate) fn end_pass(&mut self, encoder: &mut wgpu::CommandEncoder, pass: TimedPass) {
    if self.place == StampPlace::BetweenPasses {
      encoder.write_timestamp(&self.queries, self.next);
      self.passes.push(StampedPass {
        pass,
        begin: self.next - 1,
        end: self.next,
      });
      self.next += 1;
    }
  }

  /// Ends the group: every other group's stamps are written by then, their commands being submitted in order.
  pub(crate) fn finish(&self, encoder: &mut wgpu::CommandEncoder) {
    if let Some(resolve) = &self.resolve {
      resolve.record(encoder);
    }
  }
}
