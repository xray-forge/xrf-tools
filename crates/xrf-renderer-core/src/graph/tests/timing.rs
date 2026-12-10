use crate::graph::graph_owner::GraphOwner;
use crate::graph::timing::{PassSpan, StampPlace, StampedPass, TimedPass};

/// What each pass costs by its frame's `stamps`, passes laid between them as `ends` says.
fn list_costs(ends: &[(&'static str, u32, u32)], stamps: &[u64]) -> Vec<(&'static str, u64)> {
  let passes: Vec<StampedPass> = ends
    .iter()
    .map(|(name, begin, end)| StampedPass {
      pass: TimedPass {
        owner: GraphOwner::Frame,
        passes: vec![name],
      },
      begin: *begin,
      end: *end,
    })
    .collect();

  PassSpan::list(&passes, stamps)
    .into_iter()
    .map(|span| (span.pass.passes[0], span.end - span.begin))
    .collect()
}

#[test]
fn stamps_between_passes_where_the_device_can() {
  let (passes, encoders) = (
    wgpu::Features::TIMESTAMP_QUERY,
    wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS,
  );

  assert_eq!(StampPlace::of(passes | encoders), Some(StampPlace::BetweenPasses));
  assert_eq!(StampPlace::of(passes), Some(StampPlace::PassEnds));
  assert_eq!(StampPlace::of(wgpu::Features::empty()), None);
}

#[test]
fn costs_the_gaps_between_stamps_shared_by_neighbours() {
  // Two groups, the gap between them no pass's.
  let ends = [("first", 0, 1), ("second", 1, 2), ("third", 3, 4)];

  assert_eq!(
    list_costs(&ends, &[100, 130, 170, 200, 210]),
    [("first", 30), ("second", 40), ("third", 10)]
  );
  // Ticks running backwards across a pass are a driver's, not a negative cost.
  assert_eq!(
    list_costs(&ends, &[100, 130, 120, 200, 210]),
    [("first", 30), ("second", 0), ("third", 10)]
  );
}

#[test]
fn counts_passes_run_over_each_other_once() {
  let ends = [
    ("long", 0, 1),
    ("over its end", 2, 3),
    ("inside", 4, 5),
    ("after", 6, 7),
  ];

  assert_eq!(
    list_costs(&ends, &[100, 200, 150, 260, 110, 190, 300, 340]),
    [("long", 100), ("over its end", 60), ("inside", 0), ("after", 40)]
  );
}

#[test]
fn leaves_out_a_pass_whose_stamp_was_not_taken() {
  let ends = [("taken", 0, 1), ("not", 2, 3), ("after", 4, 5)];

  assert_eq!(
    list_costs(&ends, &[100, 120, 120, u64::MAX, 130, 150]),
    [("taken", 20), ("after", 20)]
  );
}
