use xrf_math::glam::Vec2;

use crate::feature::weather::wet::puddles::puddle_dry_spots::PuddleDrySpots;

#[test]
fn places_the_sites_again_only_where_the_dry_spots_changed() {
  let mut dry_spots: PuddleDrySpots = PuddleDrySpots::new();

  dry_spots.offer(&[]);
  assert!(!dry_spots.is_due(), "sites keep clear of no dry spots already");

  dry_spots.offer(&[Vec2::ONE]);
  assert!(dry_spots.is_due());

  dry_spots.offer(&[Vec2::ONE]);
  assert!(!dry_spots.is_due());

  dry_spots.abandon_frame();
  dry_spots.offer(&[Vec2::ONE]);
  assert!(
    !dry_spots.is_due(),
    "a frame that placed nothing leaves nothing to place again"
  );
}

// The level's last dry spot leaves in a frame that is never submitted, so the sites still keep clear of it.
#[test]
fn places_the_sites_again_after_an_abandoned_frame_whose_dry_spots_had_all_gone() {
  let mut dry_spots: PuddleDrySpots = PuddleDrySpots::new();

  dry_spots.offer(&[Vec2::ONE]);
  dry_spots.offer(&[]);
  dry_spots.abandon_frame();
  dry_spots.offer(&[]);

  assert!(dry_spots.is_due());
}
