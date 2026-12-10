//! The mixer has one reverb: only one scene's room may set it.

use xrf_renderer_contract::RenderSceneId;

use crate::sound::level::listener_room::ListenerRoom;
use crate::sound::level::listener_room_candidate::ListenerRoomCandidate;

fn candidate(scene: u32, is_listened: bool, is_capturing_sequence: bool) -> ListenerRoomCandidate {
  ListenerRoomCandidate {
    scene: RenderSceneId(scene),
    is_listened,
    is_capturing_sequence,
  }
}

// While a viewport records a sequence of another level, both are heard: the listened one keeps the room.
#[test]
fn keeps_the_listened_scenes_room_while_another_captures() {
  assert_eq!(
    ListenerRoom::choose([candidate(2, false, true), candidate(1, true, false)]),
    Some(RenderSceneId(1))
  );
}

#[test]
fn takes_a_capturing_scenes_room_with_none_listened() {
  assert_eq!(
    ListenerRoom::choose([
      candidate(3, false, true),
      candidate(1, false, false),
      candidate(2, false, true)
    ]),
    Some(RenderSceneId(2)),
    "the lowest numbered, whatever order the scenes are held in"
  );
}

#[test]
fn chooses_no_room_where_no_scene_is_heard() {
  assert_eq!(ListenerRoom::choose([candidate(1, false, false)]), None);
  assert_eq!(ListenerRoom::choose([]), None);
}
