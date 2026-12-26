import { ArchiveSubject, EArchiveSubject } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";

import { IArchiveEntry } from "./entry";
import { listArchiveFiles } from "./files";

/**
 * Counts the sources of a subject: the volumes of a volume set, or the mounts of a world.
 *
 * @param subject - Open subject, or null when nothing is open.
 * @returns Number of sources, or zero when nothing is open.
 */
export function getSubjectSourceCount(subject: Nullable<ArchiveSubject>): number {
  if (!subject) {
    return 0;
  }

  return subject.kind === EArchiveSubject.WORLD ? subject.world.mounts.length : subject.project.archives.length;
}

/**
 * Returns the unpacked size of a subject in bytes. A world counts only the copies the engine would load.
 *
 * @param subject - Open subject, or null when nothing is open.
 * @returns Total size, or zero when nothing is open.
 */
export function getSubjectSize(subject: Nullable<ArchiveSubject>): number {
  if (!subject) {
    return 0;
  }

  return subject.kind === EArchiveSubject.WORLD ? subject.world.sizeReal : subject.project.sizeReal;
}

/**
 * Lists the files of a subject.
 *
 * @param subject - Open subject, or null when nothing is open.
 * @returns Entries that are files; empty when nothing is open.
 */
export function listSubjectEntries(subject: Nullable<ArchiveSubject>): Array<IArchiveEntry> {
  if (!subject) {
    return [];
  }

  return subject.kind === EArchiveSubject.WORLD ? subject.world.files : listArchiveFiles(subject.project);
}

/**
 * Returns the first root path a subject was opened at.
 *
 * @param subject - Open subject, or null when nothing is open.
 * @returns Root of the volume set or first root of the world, or an empty string when nothing is open.
 */
export function getSubjectRoot(subject: Nullable<ArchiveSubject>): string {
  return subject?.roots.roots[0]?.path ?? "";
}
