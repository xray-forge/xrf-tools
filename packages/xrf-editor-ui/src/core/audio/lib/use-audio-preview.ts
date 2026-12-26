import { Channel } from "@tauri-apps/api/core";
import { audioCommands } from "@xrf/ipc/commands/audio";
import { AudioTransportId, AudioTransportState, SoundPeaks } from "@xrf/ipc/types/xrf-audio";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";
import { IAudioTransport, IAudioTransportState } from "@xrf/ui/media/audio-player";
import { useEffect, useEffectEvent, useMemo, useState } from "react";

import { toAudioTransportState } from "@/core/audio/lib/audio-transport-state";

const log: Logger = new Logger(__MODULE_NAME__);

/**
 * Number of waveform peaks read per sound: one per two pixels of a strip 4096 pixels wide.
 */
const PREVIEW_PEAKS: number = 2048;

/**
 * Open preview with its last reported state and its waveform.
 */
interface IOpenPreview {
  id: AudioTransportId;
  state: Nullable<IAudioTransportState>;
  peaks: Nullable<Float32Array>;
}

export interface IAudioPreviewOptions {
  /** Key of the sound; a new key closes the open preview and opens the next. */
  key: string;
  /** Opens the sound as a preview. */
  open: () => Promise<AudioTransportId>;
}

export interface IAudioPreview {
  /** Playback controls, or null until the preview is open and has reported its state. */
  transport: Nullable<IAudioTransport>;
  /** Reason the preview could not be opened or controlled, or null. */
  error: Nullable<string>;
}

/**
 * Previews one sound through the application's audio, with its state and waveform.
 *
 * The preview closes when the key changes or the component unmounts, even if it finishes opening after that.
 *
 * @param options - Key of the sound and how to open it, or null when there is no sound to preview.
 */
export function useAudioPreview(options: Nullable<IAudioPreviewOptions>): IAudioPreview {
  const [preview, setPreview] = useState<Nullable<IOpenPreview>>(null);
  const [error, setError] = useState<Nullable<string>>(null);

  const key: Nullable<string> = options?.key ?? null;

  const transport: Nullable<IAudioTransport> = useMemo(() => {
    if (!preview?.state) {
      return null;
    }

    const id: AudioTransportId = preview.id;

    function steer(request: Promise<unknown>): void {
      void request.catch((failure: unknown) => {
        log.warn("A preview refused a request:", failure);
        setError(String(failure));
      });
    }

    return {
      state: preview.state,
      peaks: preview.peaks,
      play: () => steer(audioCommands.playPreview(id)),
      pause: () => steer(audioCommands.pausePreview(id)),
      seek: (position: number) => steer(audioCommands.seekPreview(id, Math.round(Math.max(0, position) * 1000))),
      setLooped: (isLooped: boolean) => steer(audioCommands.setPreviewLooped(id, isLooped)),
    };
  }, [preview]);

  const onOpen = useEffectEvent((): Nullable<Promise<AudioTransportId>> => options?.open() ?? null);

  useEffect(() => {
    let isActive: boolean = true;
    let opened: Nullable<AudioTransportId> = null;

    setPreview(null);
    setError(null);

    const opening: Nullable<Promise<AudioTransportId>> = onOpen();

    /**
     * Changes the preview this effect opened, and never one a later run opened.
     */
    function update(change: (current: IOpenPreview) => IOpenPreview): void {
      setPreview((current: Nullable<IOpenPreview>) => (current && current.id === opened ? change(current) : current));
    }

    if (!opening) {
      return;
    }

    opening
      .then(async (id: AudioTransportId) => {
        if (!isActive) {
          await audioCommands.closePreview(id);

          return;
        }

        const states: Channel<AudioTransportState> = new Channel<AudioTransportState>();

        opened = id;
        states.onmessage = (state: AudioTransportState): void => {
          if (isActive) {
            update((current: IOpenPreview) => ({ ...current, state: toAudioTransportState(state) }));
          }
        };

        setPreview({ id, state: null, peaks: null });

        await audioCommands.watchPreview(id, states);

        const read: SoundPeaks = await audioCommands.readPreviewPeaks(id, PREVIEW_PEAKS);

        if (isActive) {
          update((current: IOpenPreview) => ({
            ...current,
            peaks: Float32Array.from(read.peaks, (peak: Nullable<number>) => peak ?? 0),
          }));
        }
      })
      .catch((failure: unknown) => {
        if (isActive) {
          log.warn("Could not preview the sound:", failure);
          setError(String(failure));
        }
      });

    return () => {
      isActive = false;

      if (opened !== null) {
        void audioCommands
          .closePreview(opened)
          .catch((failure: unknown) => log.warn("Could not close a preview:", failure));
      }
    };
  }, [key]);

  return { transport, error };
}
