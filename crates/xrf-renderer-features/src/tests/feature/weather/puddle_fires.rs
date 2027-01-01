use xrf_math::glam::Vec2;

use crate::feature::weather::wet::puddles::puddle_fires::PuddleFires;

#[test]
fn places_the_sites_again_only_where_the_fires_changed() {
  let mut fires: PuddleFires = PuddleFires::new();

  fires.offer(&[]);
  assert!(!fires.is_due(), "sites keep clear of no fires already");

  fires.offer(&[Vec2::ONE]);
  assert!(fires.is_due());

  fires.offer(&[Vec2::ONE]);
  assert!(!fires.is_due());

  fires.abandon_frame();
  fires.offer(&[Vec2::ONE]);
  assert!(
    !fires.is_due(),
    "a frame that placed nothing leaves nothing to place again"
  );
}

// The level's last fire leaves in a frame that is never submitted, so the sites still keep clear of it.
#[test]
fn places_the_sites_again_after_an_abandoned_frame_whose_fires_had_all_gone() {
  let mut fires: PuddleFires = PuddleFires::new();

  fires.offer(&[Vec2::ONE]);
  fires.offer(&[]);
  fires.abandon_frame();
  fires.offer(&[]);

  assert!(fires.is_due());
}
