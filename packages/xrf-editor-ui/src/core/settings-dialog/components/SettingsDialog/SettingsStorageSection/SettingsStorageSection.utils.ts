import { BYTES_PER_MEGABYTE } from "@xrf/format";

import {
  EStorageNamespace,
  getLocalStorageValue,
  isInStorageNamespace,
  listLocalStorageKeys,
  setLocalStorageValue,
} from "@/core/storage";

/**
 * Storage budget the section measures against, in bytes.
 *
 * It is the application's own figure, because the webview's per-origin limit has not been measured.
 */
export const STORAGE_BUDGET_BYTES: number = 5 * BYTES_PER_MEGABYTE;

/**
 * Bytes per UTF-16 code unit, the unit in which stored text is counted.
 */
const BYTES_PER_CODE_UNIT: number = 2;

/**
 * Groups of stored keys.
 */
export enum EStorageGroup {
  RECENT_PATHS = "recentPaths",
  FORM_VALUES = "formValues",
  LAYOUT = "layout",
  PREFERENCES = "preferences",
  OTHER = "other",
}

/**
 * Stored key and its size.
 */
export interface IStorageEntry {
  key: string;
  /** Size of the key and its value, in bytes. */
  size: number;
}

/**
 * Label, contents and rules of a storage group.
 */
export interface IStorageGroupDescriptor {
  id: EStorageGroup;
  label: string;
  description: string;
  /**
   * Whether the section offers to clear the group.
   *
   * Preferences are changed in their own settings instead. The catch-all is clearable, because it holds keys left by
   * removed features.
   */
  isClearable: boolean;
  /** Returns whether a key belongs to the group. Groups are tested in table order, so the catch-all comes last. */
  matches: (key: string) => boolean;
}

export interface IStorageGroupUsage {
  descriptor: IStorageGroupDescriptor;
  entries: Array<IStorageEntry>;
  size: number;
}

export interface IStorageUsage {
  /** Bytes of every key, equal to the sum of the groups. */
  total: number;
  groups: Array<IStorageGroupUsage>;
}

/**
 * Storage groups in display order.
 *
 * Each group but the last matches one namespace of `core/storage/keys.ts`, and namespaces do not overlap. The last
 * matches every remaining key, so the groups always sum to the total.
 */
export const STORAGE_GROUPS: ReadonlyArray<IStorageGroupDescriptor> = [
  {
    description: "Paths each picker offers again, ten per field.",
    id: EStorageGroup.RECENT_PATHS,
    isClearable: true,
    label: "Recent paths",
    matches: (key: string) => isInStorageNamespace(key, EStorageNamespace.FORM_RECENTS),
  },
  {
    description: "The value each form field is holding, restored the next time it opens.",
    id: EStorageGroup.FORM_VALUES,
    isClearable: true,
    label: "Remembered form values",
    matches: (key: string) => isInStorageNamespace(key, EStorageNamespace.FORM),
  },
  {
    description: "Which side panels are open, and how wide they are.",
    id: EStorageGroup.LAYOUT,
    isClearable: true,
    label: "Layout",
    matches: (key: string) => isInStorageNamespace(key, EStorageNamespace.PANELS),
  },
  {
    description: "Theme, developer mode, catalog view, key bindings, renderer and level viewer settings.",
    id: EStorageGroup.PREFERENCES,
    isClearable: false,
    label: "Preferences",
    matches: (key: string) => isInStorageNamespace(key, EStorageNamespace.PREFERENCE),
  },
  {
    description: "Anything else the application has left here, including keys left by features that are gone.",
    id: EStorageGroup.OTHER,
    isClearable: true,
    label: "Other",
    matches: () => true,
  },
];

/**
 * Measures local storage by group.
 *
 * @returns The total and every group, with the largest entries first.
 */
export function measureLocalStorage(): IStorageUsage {
  return groupStorageEntries(readStorageEntries());
}

/**
 * Reads every stored key and its size, without parsing the values.
 *
 * @returns One entry per key, in storage order.
 */
function readStorageEntries(): Array<IStorageEntry> {
  return listLocalStorageKeys().map((key: string) => ({
    key,
    size: (key.length + (getLocalStorageValue(key)?.length ?? 0)) * BYTES_PER_CODE_UNIT,
  }));
}

/**
 * Sorts entries into {@link STORAGE_GROUPS}, counting each once.
 *
 * @param entries - Entries to group.
 * @returns The total and every group, with the largest entries first.
 */
export function groupStorageEntries(entries: ReadonlyArray<IStorageEntry>): IStorageUsage {
  const groups: Array<IStorageGroupUsage> = STORAGE_GROUPS.map((descriptor: IStorageGroupDescriptor) => ({
    descriptor,
    entries: [],
    size: 0,
  }));

  let total: number = 0;

  for (const entry of entries) {
    // The catch-all matches everything, so a group is always found.
    const group: IStorageGroupUsage = groups.find((it) => it.descriptor.matches(entry.key)) as IStorageGroupUsage;

    group.entries.push(entry);
    group.size += entry.size;
    total += entry.size;
  }

  for (const group of groups) {
    group.entries.sort((left: IStorageEntry, right: IStorageEntry) => right.size - left.size);
  }

  return { groups, total };
}

/**
 * Formats a key count.
 *
 * @param count - Number of keys.
 * @returns The count with its noun.
 */
export function describeKeyCount(count: number): string {
  return count === 1 ? "1 key" : `${count} keys`;
}

/**
 * Removes the measured keys of one group, one write each, so storage watchers are notified.
 *
 * @param group - Measured group to clear.
 */
export function clearStorageGroup(group: IStorageGroupUsage): void {
  for (const entry of group.entries) {
    setLocalStorageValue(entry.key, null);
  }
}
