import {
  AudioDeviceDescription,
  AudioOutputChoice,
  AudioOutputStatus,
  AudioSpatialization,
  EAudioOutputChoice,
  EAudioSpatialization,
} from "@xrf/ipc/types/xrf-audio";
import { Nullable } from "@xrf/types";
import { IChoiceListFormRowOption } from "@xrf/ui/form/choice-list-row";

/**
 * Choices of how spatial sounds are played.
 */
export const AUDIO_SPATIALIZATION_OPTIONS: ReadonlyArray<IChoiceListFormRowOption<AudioSpatialization>> = [
  {
    label: "Headphones",
    value: EAudioSpatialization.HEADPHONES,
    description: "Placed around and above you through a head-related transfer function",
  },
  {
    label: "Speakers",
    value: EAudioSpatialization.SPEAKERS,
    description: "Panned between two speakers",
  },
];

/**
 * Output choice as a string key, for a choice list.
 */
export type TAudioOutputKey = string;

const SYSTEM_DEFAULT_KEY: TAudioOutputKey = EAudioOutputChoice.SYSTEM_DEFAULT;

const DEVICE_KEY_PREFIX: string = "device:";

/**
 * Converts an output choice to its list key.
 *
 * @param choice - Output choice of the settings.
 * @returns The key.
 */
export function toAudioOutputKey(choice: AudioOutputChoice): TAudioOutputKey {
  return choice.kind === EAudioOutputChoice.DEVICE ? `${DEVICE_KEY_PREFIX}${choice.id}` : SYSTEM_DEFAULT_KEY;
}

/**
 * Converts a list key back to its output choice.
 *
 * @param key - Key from `toAudioOutputKey`.
 * @returns The output choice.
 */
export function fromAudioOutputKey(key: TAudioOutputKey): AudioOutputChoice {
  return key.startsWith(DEVICE_KEY_PREFIX)
    ? { kind: EAudioOutputChoice.DEVICE, id: key.slice(DEVICE_KEY_PREFIX.length) }
    : { kind: EAudioOutputChoice.SYSTEM_DEFAULT };
}

/**
 * Lists the output devices to choose from: the system default, every offered device, and the chosen one while missing.
 *
 * @param devices - Devices the system offers, or null before they are read.
 * @param choice - Output choice of the settings.
 */
export function listAudioOutputOptions(
  devices: Nullable<ReadonlyArray<AudioDeviceDescription>>,
  choice: AudioOutputChoice
): ReadonlyArray<IChoiceListFormRowOption<TAudioOutputKey>> {
  const options: Array<IChoiceListFormRowOption<TAudioOutputKey>> = [
    {
      label: "System default",
      value: SYSTEM_DEFAULT_KEY,
      description: "Follows the device the system plays on, as it changes",
    },
    ...(devices ?? []).map((device: AudioDeviceDescription) => ({
      label: device.name,
      value: toAudioOutputKey({ kind: EAudioOutputChoice.DEVICE, id: device.id }),
      description: device.isDefault ? "The system's default device now" : undefined,
    })),
  ];
  const chosen: TAudioOutputKey = toAudioOutputKey(choice);

  if (!options.some((option: IChoiceListFormRowOption<TAudioOutputKey>) => option.value === chosen)) {
    options.push({
      label: "Missing device",
      value: chosen,
      description: "Not connected; the system default plays until it returns",
    });
  }

  return options;
}

/**
 * Describes the output device in use, for the text of the device row.
 *
 * @param output - Output status, or null before it is read.
 * @returns The description.
 */
export function describeAudioOutput(output: Nullable<AudioOutputStatus>): string {
  const lead: string = "The device sound plays on. The system default follows the system as it changes.";

  if (!output) {
    return lead;
  }

  if (output.failure) {
    return `${lead} No device plays: ${output.failure}`;
  }

  const playing: string = `Playing on ${output.deviceName ?? "an unnamed device"} at ${output.sampleRate} Hz.`;

  return output.isFallback
    ? `${lead} The chosen device is missing, so the system default plays. ${playing}`
    : `${lead} ${playing}`;
}
