import { ReactElement, useCallback } from "react";

import { Alert } from "#/feedback";

import { IAudioTransport } from "./audio-transport";
import { AudioPlayerControls } from "./AudioPlayerControls";
import { AudioWaveform } from "./AudioWaveform";

export interface IAudioPlayerProps {
  /** Transport that plays the sound and owns its playback state. */
  transport: IAudioTransport;
  /** Volume in `[0, 1]`, kept and applied by the caller. */
  volume: number;
  onVolumeChange: (volume: number) => void;
}

/**
 * Player of one sound with playback controls, a waveform and a volume slider.
 */
export function AudioPlayer({ transport, volume, onVolumeChange }: IAudioPlayerProps): ReactElement {
  const { state, peaks } = transport;

  const isPlaying: boolean = state.playback === "playing";

  const onTogglePlay = useCallback(() => {
    if (isPlaying) {
      transport.pause();
    } else {
      transport.play();
    }
  }, [isPlaying, transport]);

  const onToggleLoop = useCallback(() => transport.setLooped(!state.isLooped), [state.isLooped, transport]);

  const onSeek = useCallback((position: number) => transport.seek(position), [transport]);

  return (
    <div className={"flex w-full flex-col gap-2"}>
      {state.failure ? <Alert severity={"error"}>{state.failure}</Alert> : null}

      <AudioWaveform
        peaks={peaks}
        position={state.position}
        duration={state.duration}
        onSeek={onSeek}
        onTogglePlay={onTogglePlay}
      />

      <AudioPlayerControls
        isPlaying={isPlaying}
        isLooping={state.isLooped}
        position={state.position}
        duration={state.duration}
        volume={volume}
        onTogglePlay={onTogglePlay}
        onToggleLoop={onToggleLoop}
        onVolumeChange={onVolumeChange}
      />
    </div>
  );
}
