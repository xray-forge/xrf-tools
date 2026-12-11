import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

/** Which of the two things the picker is opening. */
export enum EVisualOpenMode {
  DIRECTORY = "directory",
  MODEL = "model",
}

export const OPEN_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<EVisualOpenMode>> = [
  { value: EVisualOpenMode.DIRECTORY, label: "Folder", "aria-label": "Open folder" },
  { value: EVisualOpenMode.MODEL, label: "Model", "aria-label": "Open model" },
];

export const OPEN_MODES: ReadonlyArray<EVisualOpenMode> = OPEN_MODE_OPTIONS.map((option) => option.value);
