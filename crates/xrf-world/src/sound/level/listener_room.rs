use xrf_renderer_contract::RenderSceneId;

use crate::sound::level::listener_room_candidate::ListenerRoomCandidate;

/// Choice of the scene whose room the mixer's single reverb follows.
///
/// Two scenes are heard at once only while a viewport draws a sequence of a scene other than the listener's.
pub(crate) struct ListenerRoom;

impl ListenerRoom {
  /// Returns the listener's scene, else the lowest numbered one capturing a sequence; `None` leaves the reverb silent.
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
