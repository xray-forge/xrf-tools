import { AudioTransportState } from "@xrf/ipc/types/xrf-audio";
import { IAudioTransportState } from "@xrf/ui/media/audio-player";

/**
 * Converts a preview's state from the backend's milliseconds to a player's seconds.
 */
export function toAudioTransportState(state: AudioTransportState): IAudioTransportState {
  return {
    playback: state.playback,
    position: state.position / 1000,
    duration: state.duration / 1000,
    isLooped: state.isLooped,
    failure: state.failure,
  };
}
