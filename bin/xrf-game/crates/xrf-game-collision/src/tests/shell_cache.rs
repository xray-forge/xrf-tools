//! Reads each visual's shell once, keeping why one gave none so it is not read again.

use std::sync::Arc;

use xrf_physics::ObstacleShape;

use crate::fixtures::fixture_shells::FixtureShells;
use crate::shell::shell_cache::ShellCache;

fn cache() -> (ShellCache, Arc<FixtureShells>) {
  let shells: Arc<FixtureShells> = Arc::new(FixtureShells::of_fixture());

  (ShellCache::new(Arc::clone(&shells) as _), shells)
}

#[test]
fn reads_a_boned_visual_by_its_bones_and_a_rigid_one_by_its_bounds() {
  let (mut cache, _) = cache();
  let barrel: ObstacleShape = cache
    .find_or_read(FixtureShells::BARREL)
    .expect("the barrel's shell")
    .clone();
  let crate_shell: ObstacleShape = cache
    .find_or_read(FixtureShells::CRATE)
    .expect("the crate's shell")
    .clone();

  // The barrel's lid is marked without physics, so its root's cylinder alone stands.
  assert_eq!((barrel.get_parts(), crate_shell.get_parts()), (1, 1));
}

#[test]
fn reads_each_visual_once_keeping_why_one_gave_no_shell() {
  let (mut cache, shells) = cache();

  cache.prefetch([FixtureShells::CRATE, FixtureShells::CRATE, "physics\\missing"]);

  let reads: usize = shells.count_reads();
  let refused: String = cache
    .find_or_read("physics\\missing")
    .expect_err("no shell for a missing visual")
    .to_owned();

  cache.find_or_read(FixtureShells::CRATE).expect("the crate's shell");

  assert!(refused.contains("physics\\missing"), "{refused}");
  assert_eq!(shells.count_reads(), reads, "nothing read again");
  assert_eq!((cache.count_read(), cache.count_refused()), (2, 1));
}
