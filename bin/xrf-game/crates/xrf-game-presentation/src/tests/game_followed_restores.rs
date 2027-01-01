use xrf_game_loop::LoopEvent;

use crate::play::game_followed_restores::GameFollowedRestores;

fn told(restores: u64) -> LoopEvent<()> {
  LoopEvent {
    tick: 5,
    restores,
    event: (),
  }
}

#[test]
fn follows_each_load_once_whether_a_frame_or_an_event_tells_it_first() {
  let mut followed: GameFollowedRestores = GameFollowedRestores::default();

  assert!(!followed.follow::<()>(None, &[]), "no frame yet");
  assert!(!followed.follow(Some(0), &[told(0)]));
  assert!(followed.follow::<()>(Some(1), &[]), "a load that told no event");
  assert!(!followed.follow(Some(1), &[told(1)]));
  assert!(
    followed.follow(Some(1), &[told(1), told(2)]),
    "an event before its frame"
  );
  assert!(!followed.follow::<()>(None, &[]));
}

#[test]
fn outdates_the_events_of_before_the_last_load() {
  let mut followed: GameFollowedRestores = GameFollowedRestores::default();

  followed.follow(Some(1), &[told(0), told(1)]);

  assert!(followed.is_outdated(&told(0)));
  assert!(!followed.is_outdated(&told(1)));
}
