use std::time::{Duration, Instant};

use xrf_streaming::LoadWorkers;

use crate::fixtures::test_workers::create_workers;
use crate::scene::level::load::scene_content_staging::SceneContentStaging;

fn wait<T: Send + Sync + 'static>(staging: &mut SceneContentStaging<T>) -> Option<T> {
  let started: Instant = Instant::now();

  while staging.is_staged() && started.elapsed() < Duration::from_secs(10) {
    if let Some(part) = staging.take() {
      return Some(part);
    }

    std::thread::yield_now();
  }

  None
}

#[test]
fn takes_a_part_once_after_its_loader_built_it() {
  let workers: LoadWorkers = create_workers();
  let mut staging: SceneContentStaging<u32> = SceneContentStaging::default();

  assert!(!staging.is_staged());
  assert_eq!(staging.take(), None);

  staging.stage(&workers, "part", || 7);

  assert!(staging.is_staged());
  assert_eq!(wait(&mut staging), Some(7));
  assert!(!staging.is_staged());
  assert_eq!(staging.take(), None);
}

// A level's part posted twice in a row must end as the later one, however long the first takes.
#[test]
fn takes_the_latest_part_alone_and_none_once_cancelled() {
  let workers: LoadWorkers = create_workers();
  let mut staging: SceneContentStaging<u32> = SceneContentStaging::default();

  staging.stage(&workers, "part", || {
    std::thread::sleep(Duration::from_millis(30));

    1
  });
  staging.stage(&workers, "part", || 2);

  assert_eq!(wait(&mut staging), Some(2));

  staging.stage(&workers, "part", || 3);
  staging.cancel();

  assert!(!staging.is_staged());
  assert_eq!(staging.take(), None);
}
