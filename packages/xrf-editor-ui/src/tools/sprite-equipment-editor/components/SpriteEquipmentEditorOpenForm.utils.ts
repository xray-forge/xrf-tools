import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

/**
 * Source the open form reads the sheet from.
 */
export enum EEquipmentOpenMode {
  /** Game directory, read as the engine mounts it: loose gamedata files override the archives. */
  GAME = "game",
  /** One sheet file and its config, for a sheet outside a game tree. */
  SPRITE = "sprite",
}

/**
 * Choices of the open form's mode.
 */
export const OPEN_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<EEquipmentOpenMode>> = [
  { value: EEquipmentOpenMode.GAME, label: "Game", "aria-label": "Open game" },
  { value: EEquipmentOpenMode.SPRITE, label: "Sprite", "aria-label": "Open sprite" },
];

export const OPEN_MODES: ReadonlyArray<EEquipmentOpenMode> = OPEN_MODE_OPTIONS.map(
  (option: IChoiceFormRowOption<EEquipmentOpenMode>) => option.value
);

/**
 * Description of the open form in each mode.
 */
export const OPEN_MODE_DESCRIPTIONS: Readonly<Record<EEquipmentOpenMode, string>> = {
  [EEquipmentOpenMode.GAME]:
    "Finds the sheet and the configuration naming its icons the way the engine does, through the game's archives and " +
    "the loose gamedata tree standing in front of them. Nothing is written.",
  [EEquipmentOpenMode.SPRITE]:
    "Reads one sheet and the configuration beside it, for a sheet that is not in a game tree. Nothing is written.",
};
