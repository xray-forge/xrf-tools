import { formatPercent } from "@xrf/format";
import {
  ArchiveDescriptor,
  ArchiveFileDescriptor,
  ArchiveSharedPayload,
  EArchiveEntryCoding,
} from "@xrf/ipc/types/xrf-archive";
import { ArchiveProject } from "@xrf/ipc/types/xrf-editor-archives";
import { assertExhaustive, Nullable } from "@xrf/types";

/**
 * Describes how an entry's payload is stored, with the share of its size kept when compressed.
 *
 * It reads the recorded coding, not the sizes, which would call an LZ4 entry that did not shrink raw.
 *
 * @param descriptor - Entry to describe.
 * @returns Label of the coding.
 */
export function describeArchiveCoding(descriptor: ArchiveFileDescriptor): string {
  const ratio: string = formatPercent(descriptor.sizeReal ? descriptor.sizeCompressed / descriptor.sizeReal : 0, 1);

  switch (descriptor.coding) {
    case EArchiveEntryCoding.RAW:
      return "Stored";

    case EArchiveEntryCoding.LZO:
      return `LZO (${ratio})`;

    case EArchiveEntryCoding.LZ4:
      return `LZ4 blocks (${ratio})`;

    case EArchiveEntryCoding.UNKNOWN:
      return "Unknown coding, which these tools cannot read";

    default:
      return assertExhaustive(descriptor.coding);
  }
}

/**
 * Lists the files of an archive project.
 *
 * Volumes also record directories as entries, so use this instead of `project.files` to list or count files.
 *
 * @param project - Open archive project, or null when none is open.
 * @returns Descriptors of the entries that are files.
 */
export function listArchiveFiles(project: Nullable<ArchiveProject>): Array<ArchiveFileDescriptor> {
  return project
    ? Object.values(project.files).filter((descriptor: ArchiveFileDescriptor) => !descriptor.isDirectory)
    : [];
}

/**
 * Finds the volume that holds an entry's payload.
 *
 * @param project - Open archive project, or null when none is open.
 * @param descriptor - Entry whose volume to find.
 * @returns Volume of the entry, or null when the project has none at the entry's position.
 */
export function getArchiveVolumeOf(
  project: Nullable<ArchiveProject>,
  descriptor: Nullable<ArchiveFileDescriptor>
): Nullable<ArchiveDescriptor> {
  return project && descriptor ? (project.archives[descriptor.volume] ?? null) : null;
}

/**
 * Finds the shared payload an entry is read from.
 *
 * The match is on volume, offset, sizes and CRC, as in the backend, and not on the name.
 *
 * @param payloads - Shared payloads of the open project.
 * @param descriptor - Entry to look up.
 * @returns Shared payload, or null when no other entry reads the same bytes.
 */
export function findSharedPayloadOf(
  payloads: Array<ArchiveSharedPayload>,
  descriptor: Nullable<ArchiveFileDescriptor>
): Nullable<ArchiveSharedPayload> {
  if (!descriptor || descriptor.isDirectory) {
    return null;
  }

  return (
    payloads.find(
      (payload: ArchiveSharedPayload) =>
        payload.volume === descriptor.volume &&
        payload.offset === descriptor.offset &&
        payload.sizeCompressed === descriptor.sizeCompressed &&
        payload.sizeReal === descriptor.sizeReal &&
        payload.crc === descriptor.crc
    ) ?? null
  );
}

/**
 * Lists the other entries read from the same bytes as an entry.
 *
 * @param payloads - Shared payloads of the open project.
 * @param descriptor - Entry to look up.
 * @returns Names in the backend's order; empty when the payload is not shared.
 */
export function listPayloadSharersOf(
  payloads: Array<ArchiveSharedPayload>,
  descriptor: Nullable<ArchiveFileDescriptor>
): Array<string> {
  return findSharedPayloadOf(payloads, descriptor)?.names.filter((name: string) => name !== descriptor?.name) ?? [];
}
