use crate::compare::LightSpread;

fn spread(steps: &[u8]) -> LightSpread {
  let mut spread: LightSpread = LightSpread::default();

  for step in steps {
    spread.add(*step);
  }

  spread
}

#[test]
fn counts_each_point_within_every_bound_that_holds_it() {
  let spread: LightSpread = spread(&[0, 0, 1, 2, 3, 8, 9, 200]);

  assert_eq!(spread.get_count(), 8);
  assert_eq!(spread.get_within(0), 2);
  assert_eq!(spread.get_within(1), 3);
  assert_eq!(spread.get_within(2), 4);
  assert_eq!(spread.get_within(4), 5);
  assert_eq!(spread.get_within(8), 6);
  assert_eq!(spread.get_within(32), 7);
  assert_eq!(spread.get_within(u8::MAX), 8);
}

#[test]
fn names_its_shares_rounded_down_and_its_worst() {
  let mut steps: Vec<u8> = vec![0; 1998];

  steps.extend([3, 113]);

  assert_eq!(
    spread(&steps).to_string(),
    "the same at 99.9% of 2000 points, within 2 steps of 255 at 99.9%, 8 at 99.9%, 32 at 99.9%, the worst 113 apart"
  );
}

#[test]
fn names_no_share_of_no_point() {
  assert_eq!(
    LightSpread::default().to_string(),
    "the same at 0.0% of 0 points, within 2 steps of 255 at 0.0%, 8 at 0.0%, 32 at 0.0%, the worst 0 apart"
  );
}
