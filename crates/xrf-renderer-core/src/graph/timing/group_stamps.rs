use crate::graph::timing::pass_stamps::PassStamps;
use crate::graph::timing::stamp_place::StampPlace;
use crate::graph::timing::stamp_resolve::StampResolve;
use crate::graph::timing::stamped_pass::StampedPass;
use crate::graph::timing::timed_pass::TimedPass;

/// One encode group's timestamps, in its own range of the frame's query set so groups can record in parallel.
///
/// When stamps go between passes, the last group also resolves the frame's.
pub(crate) struct GroupStamps {
  place: StampPlace,
  queries: wgpu::QuerySet,
  /// Query index of the group's next stamp.
  next: u32,
  /// Passes stamped so far.
  pub passes: Vec<StampedPass>,
  resolve: Option<StampResolve>,
}

impl GroupStamps {
  /// Creates a range starting at the query `first`, as long as `StampPlace::count_stamps` gives for the group.
  pub(crate) fn new(place: StampPlace, queries: wgpu::QuerySet, first: u32, resolve: Option<StampResolve>) -> Self {
    Self {
      place,
      queries,
      next: first,
      passes: Vec::new(),
      resolve,
    }
  }

  /// Stamps the start of the group's encoder, from which its first pass is timed.
  pub(crate) fn begin(&mut self, encoder: &mut wgpu::CommandEncoder) {
    if self.place == StampPlace::BetweenPasses {
      encoder.write_timestamp(&self.queries, self.next);
      self.next += 1;
    }
  }

  /// Returns the stamps the next render or compute pass writes at its own ends, or `None` when `end_pass` times it.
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

  /// Stamps the end of the pass just recorded, unless it stamps its own ends.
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

  /// Ends the group, resolving the frame's stamps when it is the last; the other groups' commands are submitted before
  /// it.
  pub(crate) fn finish(&self, encoder: &mut wgpu::CommandEncoder) {
    if let Some(resolve) = &self.resolve {
      resolve.record(encoder);
    }
  }
}
