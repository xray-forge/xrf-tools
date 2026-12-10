use xrf_renderer_contract::RenderSceneId;

use crate::sound::level::listener_room_candidate::ListenerRoomCandidate;

/// Which scene's room the mixer's one reverb follows. Two scenes are heard at once only while a viewport draws a
/// sequence of a scene other than the one listened to, and the listener stands in only one room.
pub(crate) struct ListenerRoom;

impl ListenerRoom {
  /// The listened scene, else, with none listened, the lowest numbered of those capturing a sequence; none where no
  /// scene is heard, which leaves the reverb silent.
  pub(crate) fn choose(scenes: impl IntoIterator<Item = ListenerRoomCandidate>) -> Option<RenderSceneId> {
    let mut capturing: Option<RenderSceneId> = None;

    for candidate in scenes {
      if candidate.is_listened {
        return Some(candidate.scene);
      }

      if candidate.is_capturing_sequence {
        capturing = Some(capturing.map_or(candidate.scene, |chosen| chosen.min(candidate.scene)));
      }
    }

    capturing
  }
}
