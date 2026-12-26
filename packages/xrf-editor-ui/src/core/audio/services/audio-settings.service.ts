import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, RefObservable, runInAction } from "@wirestate/mobx";
import { audioCommands } from "@xrf/ipc/commands/audio";
import {
  AudioDeviceDescription,
  AudioOutputChoice,
  AudioOutputStatus,
  AudioSpatialization,
} from "@xrf/ipc/types/xrf-audio";
import { AudioSettings } from "@xrf/ipc/types/xrf-editor-audio";
import { Logger } from "@xrf/logging";
import { saturate } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { readAudioVolume, TAudioVolume } from "@/core/audio/lib/audio-volumes";

/**
 * Sound settings of the application: output device, volumes, background volume and spatialization.
 *
 * The backend stores them between runs. Each change is sent to it, and the settings it stored come back.
 */
@Injectable()
export class AudioSettingsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Settings the backend plays with, or null before they are read. */
  @RefObservable()
  public settings: Nullable<AudioSettings> = null;

  /** Output devices at the last read, or null before it. */
  @RefObservable()
  public devices: Nullable<ReadonlyArray<AudioDeviceDescription>> = null;

  /** Output status at the last read, or null before it. */
  @RefObservable()
  public output: Nullable<AudioOutputStatus> = null;

  /** Number of writes sent, so only the answer to the latest one is applied. */
  private writes: number = 0;

  /**
   * Volume of previews, in `[0, 1]`.
   */
  @Computed()
  public get previewsVolume(): number {
    return this.getVolume("previews");
  }

  /**
   * Returns a volume in `[0, 1]`, or 1 before the settings are read.
   */
  public getVolume(volume: TAudioVolume): number {
    return readAudioVolume(this.settings?.volumes[volume]);
  }

  @OnProvision()
  public onProvision(): void {
    void this.read();
  }

  /**
   * Reads the settings from the backend; a failure is logged and keeps the current ones.
   */
  @BoundAction()
  public async read(): Promise<void> {
    try {
      const settings: AudioSettings = await audioCommands.describeSettings();

      runInAction(() => (this.settings = settings));
    } catch (error: unknown) {
      this.log.warn("Could not read the audio settings:", error);
    }
  }

  /**
   * Reads the system's output devices and the current output status.
   */
  @BoundAction()
  public async readDevices(): Promise<void> {
    try {
      const [devices, output] = await Promise.all([audioCommands.listDevices(), audioCommands.describeOutput()]);

      runInAction(() => {
        this.devices = devices;
        this.output = output;
      });
    } catch (error: unknown) {
      this.log.warn("Could not list the audio devices:", error);
    }
  }

  /**
   * Sets a volume, clamped to `[0, 1]`.
   */
  @BoundAction()
  public setVolume(volume: TAudioVolume, value: number): void {
    if (this.settings) {
      void this.write({
        ...this.settings,
        volumes: { ...this.settings.volumes, [volume]: saturate(value) },
      });
    }
  }

  @BoundAction()
  public setPreviewsVolume(value: number): void {
    this.setVolume("previews", value);
  }

  @BoundAction()
  public setOutput(output: AudioOutputChoice): void {
    if (this.settings) {
      this.log.info("Set audio output:", output);

      void this.write({ ...this.settings, output }).then(() => this.readDevices());
    }
  }

  /**
   * Sets the share of the master volume heard while no window has focus, clamped to `[0, 1]`.
   */
  @BoundAction()
  public setBackground(value: number): void {
    if (this.settings) {
      void this.write({ ...this.settings, background: saturate(value) });
    }
  }

  @BoundAction()
  public setSpatialization(spatialization: AudioSpatialization): void {
    if (this.settings) {
      void this.write({ ...this.settings, spatialization });
    }
  }

  /**
   * Applies the settings at once, then the ones the backend stored, unless a later write was sent meanwhile.
   *
   * A refused write reads the settings again, so the page shows what the backend plays.
   */
  private async write(settings: AudioSettings): Promise<void> {
    const write: number = ++this.writes;

    this.settings = settings;

    try {
      const kept: AudioSettings = await audioCommands.setSettings(settings);

      if (write === this.writes) {
        runInAction(() => (this.settings = kept));
      }
    } catch (error: unknown) {
      this.log.warn("The audio settings were not kept:", error);

      if (write === this.writes) {
        await this.read();
      }
    }
  }
}
