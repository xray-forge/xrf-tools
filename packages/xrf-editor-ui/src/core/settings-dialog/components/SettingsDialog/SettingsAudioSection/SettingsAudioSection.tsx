import { useInjection } from "@wirestate/react";
import { formatPercent } from "@xrf/format";
import { EAudioSpatialization } from "@xrf/ipc/types/xrf-audio";
import { AudioSettings } from "@xrf/ipc/types/xrf-editor-audio";
import { useMountEffect } from "@xrf/react/mount-effect";
import { Nullable } from "@xrf/types";
import { ChoiceListFormRow } from "@xrf/ui/form/choice-list-row";
import { SliderFormRow } from "@xrf/ui/form/slider-row";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { ReactElement } from "react";

import {
  AUDIO_VOLUME_DESCRIPTIONS,
  AUDIO_VOLUME_LABELS,
  AUDIO_VOLUMES,
  TAudioVolume,
} from "@/core/audio/lib/audio-volumes";
import { AudioSettingsService } from "@/core/audio/services/audio-settings.service";

import {
  AUDIO_SPATIALIZATION_OPTIONS,
  describeAudioOutput,
  fromAudioOutputKey,
  listAudioOutputOptions,
  TAudioOutputKey,
  toAudioOutputKey,
} from "./SettingsAudioSection.utils";

/**
 * How the application plays sound: on which device, how loud each category, how spatial sounds reach the ears, and
 * how much is heard in the background.
 */
export function SettingsAudioSection(): ReactElement {
  const audioSettingsService: AudioSettingsService = useInjection(AudioSettingsService);

  const settings: Nullable<AudioSettings> = audioSettingsService.settings;

  useMountEffect(() => {
    void audioSettingsService.readDevices();
  });

  if (!settings) {
    return <DelayedProgress />;
  }

  return (
    <div className={"flex flex-col gap-6"}>
      <ChoiceListFormRow
        label={"Output device"}
        description={describeAudioOutput(audioSettingsService.output)}
        options={listAudioOutputOptions(audioSettingsService.devices, settings.output)}
        value={toAudioOutputKey(settings.output)}
        onChange={(key: TAudioOutputKey) => audioSettingsService.setOutput(fromAudioOutputKey(key))}
      />

      {AUDIO_VOLUMES.map((volume: TAudioVolume) => (
        <SliderFormRow
          key={volume}
          label={AUDIO_VOLUME_LABELS[volume]}
          description={AUDIO_VOLUME_DESCRIPTIONS[volume]}
          value={audioSettingsService.getVolume(volume)}
          min={0}
          max={1}
          step={0.01}
          format={formatPercent}
          onChange={(value: number) => audioSettingsService.setVolume(volume, value)}
        />
      ))}

      <ChoiceListFormRow
        label={"Spatial sound"}
        description={"How sounds placed in a level reach your ears."}
        options={AUDIO_SPATIALIZATION_OPTIONS}
        value={settings.spatialization ?? EAudioSpatialization.HEADPHONES}
        onChange={audioSettingsService.setSpatialization}
      />

      <SliderFormRow
        label={"In the background"}
        description={"While no window has the focus, 0% is silent and 100% is as loud as in the foreground."}
        value={settings.background ?? 0}
        min={0}
        max={1}
        step={0.01}
        format={formatPercent}
        onChange={audioSettingsService.setBackground}
      />
    </div>
  );
}
