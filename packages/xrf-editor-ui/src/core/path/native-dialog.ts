import { open, save } from "@tauri-apps/plugin-dialog";
import { getPathDirectory } from "@xrf/path";
import { Nullable, Optional } from "@xrf/types";

import { IFileFilter } from "@/core/path/file-filters";
import { isPathPresent } from "@/core/path/presence";

export interface INativeDialogOptions {
  title: string;
  /**
   * Path the dialog opens at: the path itself when it exists, otherwise its directory, otherwise the host's choice.
   *
   * A save dialog also keeps a missing name when its directory exists, and a bare name.
   */
  start?: Nullable<string>;
}

export interface INativeFileDialogOptions extends INativeDialogOptions {
  /** File types offered, in order; every file when absent. */
  filters?: Nullable<ReadonlyArray<IFileFilter>>;
}

export interface INativeDirectoryDialogOptions extends INativeDialogOptions {
  /** Whether the directory is a destination that may not exist yet, so a missing name is kept. */
  isDestination?: boolean;
}

/**
 * Asks the user for an existing file to read.
 *
 * @returns Selected path, or null when the dialog was dismissed.
 */
export async function askToOpen({ title, start, filters }: INativeFileDialogOptions): Promise<Nullable<string>> {
  return open({
    defaultPath: await resolveDialogStart(start, { isSave: false }),
    directory: false,
    filters: toDialogFilters(filters),
    multiple: false,
    title,
  });
}

/**
 * Asks the user for a directory.
 *
 * @returns Selected path, or null when the dialog was dismissed.
 */
export async function askToOpenDirectory({
  title,
  start,
  isDestination = false,
}: INativeDirectoryDialogOptions): Promise<Nullable<string>> {
  return open({
    defaultPath: await resolveDialogStart(start, { isSave: isDestination }),
    directory: true,
    multiple: false,
    title,
  });
}

/**
 * Asks the user where to write a file; the host confirms replacing an existing one.
 *
 * @returns Path as typed, or null when the dialog was dismissed.
 */
export async function askToSave({ title, start, filters }: INativeFileDialogOptions): Promise<Nullable<string>> {
  return save({
    defaultPath: await resolveDialogStart(start, { isSave: true }),
    filters: toDialogFilters(filters),
    title,
  });
}

/**
 * Resolves the path a native dialog opens at.
 *
 * Without one the host opens where any tool last used a dialog. A save keeps a missing name whose directory exists,
 * since opening the directory alone would lose the name.
 *
 * @returns Path to open at, or undefined to leave it to the host.
 */
async function resolveDialogStart(
  current: Optional<Nullable<string>>,
  { isSave }: { isSave: boolean }
): Promise<Optional<string>> {
  if (!current) {
    return undefined;
  }

  const directory: string = getPathDirectory(current);

  // A bare name only suggests the file name, in the directory the host opens.
  if (isSave && !directory) {
    return current;
  }

  if (await isPathPresent(current)) {
    return current;
  }

  if (!directory || !(await isPathPresent(directory))) {
    return undefined;
  }

  return isSave ? current : directory;
}

/**
 * Copies the filters to the mutable list the plugin takes, or undefined for every file.
 */
function toDialogFilters(filters: Optional<Nullable<ReadonlyArray<IFileFilter>>>): Optional<Array<IFileFilter>> {
  return filters ? [...filters] : undefined;
}
