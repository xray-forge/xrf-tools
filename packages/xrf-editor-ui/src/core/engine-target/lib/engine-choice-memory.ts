import { EXrayEngineChoice } from "@xrf/ipc/types/xrf-engine-target";
import { isRecord, Nullable } from "@xrf/types";

import { ENGINE_CHOICES_STORAGE_KEY, parseLocalStorageValueSafe, setLocalStorageValueSafe } from "@/core/storage";

/**
 * Number of roots remembered; the least recently set is dropped first.
 */
const REMEMBERED_ROOTS: number = 32;

/**
 * Returns the storage key of a game root, without case and trailing separators, as the host compares paths.
 */
export function toEngineChoiceMemoryKey(root: string): string {
  return root.replace(/[\\/]+$/, "").toLowerCase();
}

/**
 * Reads the engine remembered for a game root, or Auto when there is none or `root` is null.
 */
export function readEngineChoice(root: Nullable<string>): EXrayEngineChoice {
  if (!root) {
    return EXrayEngineChoice.AUTO;
  }

  const stored: unknown = readChoices()[toEngineChoiceMemoryKey(root)];

  return isOverride(stored) ? stored : EXrayEngineChoice.AUTO;
}

/**
 * Remembers the engine of a game root; Auto removes the entry.
 */
export function writeEngineChoice(root: string, choice: EXrayEngineChoice): void {
  const key: string = toEngineChoiceMemoryKey(root);
  const choices: Record<string, unknown> = readChoices();

  delete choices[key];

  // Insertion order is recency: the newest entry is last.
  const kept: Array<[string, unknown]> = Object.entries(choices).filter(([, stored]) => isOverride(stored));

  if (choice !== EXrayEngineChoice.AUTO) {
    kept.push([key, choice]);
  }

  setLocalStorageValueSafe(
    ENGINE_CHOICES_STORAGE_KEY,
    JSON.stringify(Object.fromEntries(kept.slice(-REMEMBERED_ROOTS)))
  );
}

function readChoices(): Record<string, unknown> {
  const stored: unknown = parseLocalStorageValueSafe(ENGINE_CHOICES_STORAGE_KEY);

  return isRecord(stored) ? { ...stored } : {};
}

function isOverride(value: unknown): value is EXrayEngineChoice.VANILLA | EXrayEngineChoice.EXTENDED {
  return value === EXrayEngineChoice.VANILLA || value === EXrayEngineChoice.EXTENDED;
}
