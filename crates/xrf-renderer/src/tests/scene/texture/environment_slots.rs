use xrf_collections::HashSet;

use crate::scene::texture::environment_slots::EnvironmentSlots;

#[test]
fn a_cube_no_scene_samples_is_freed_and_its_slot_taken_by_the_next() {
  let mut slots: EnvironmentSlots = EnvironmentSlots::default();
  let (kept, dropped): (u32, u32) = (slots.request("kept"), slots.request("dropped"));
  let generation: u64 = slots.get_generation();

  slots.retain(&HashSet::from([kept]));

  assert_eq!(slots.get(dropped), None);
  assert_ne!(slots.get_generation(), generation);
  assert_eq!(slots.request("kept"), kept);
  assert_eq!(slots.request("next"), dropped);
  assert_eq!(slots.get(dropped), Some("next"));
}
