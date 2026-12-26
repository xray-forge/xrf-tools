import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { ARCHIVE_VOLUME_FILE_EXTENSIONS } from "@/core/archive/lib/volume-options";
import { IFileFilter } from "@/core/path/file-filters";

/**
 * Kind of source the form opens.
 */
export enum EArchiveOpenMode {
  DIRECTORY = "directory",
  ARCHIVE = "archive",
  /** Game directory, read as the engine mounts it. */
  GAME = "game",
  /** Gamedata directory with loose files. */
  GAMEDATA = "gamedata",
}

/**
 * Choices of the open mode, widest first.
 */
export const OPEN_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<EArchiveOpenMode>> = [
  { value: EArchiveOpenMode.GAME, label: "Game", "aria-label": "Open game" },
  { value: EArchiveOpenMode.GAMEDATA, label: "Gamedata", "aria-label": "Open gamedata" },
  { value: EArchiveOpenMode.DIRECTORY, label: "Directory", "aria-label": "Open directory" },
  { value: EArchiveOpenMode.ARCHIVE, label: "Archive", "aria-label": "Open archive" },
];

export const OPEN_MODES: ReadonlyArray<EArchiveOpenMode> = OPEN_MODE_OPTIONS.map((option) => option.value);

/**
 * Description of each open mode.
 */
export const OPEN_MODE_DESCRIPTIONS: Readonly<Record<EArchiveOpenMode, string>> = {
  [EArchiveOpenMode.GAMEDATA]: "Indexes the loose files in a gamedata directory for browsing.",
  [EArchiveOpenMode.DIRECTORY]: "Indexes every archive in the directory for browsing.",
  [EArchiveOpenMode.ARCHIVE]: "Indexes one archive volume for browsing.",
  [EArchiveOpenMode.GAME]:
    "Indexes the game the way the engine mounts it: its archives, and the loose gamedata tree standing in front of " +
    "them.",
};

/**
 * Dialog filter for archive volumes.
 */
export const ARCHIVE_FILTERS: Array<IFileFilter> = [
  { name: "Archive volume", extensions: [...ARCHIVE_VOLUME_FILE_EXTENSIONS] },
  { name: "All files", extensions: ["*"] },
];
