import { ArchiveSpawnSection } from "@xrf/ipc/types/xrf-editor-archives";

import { formatChunkId } from "../ArchiveDescriptionPreview.utils";

/**
 * Smallest share of the file that is shown for a section, as a fraction.
 */
const NOTABLE_SHARE: number = 0.01;

/**
 * Formats the name of a section.
 *
 * @param section - Section of the set.
 * @returns Name, or the id in hexadecimal for a section the format does not name.
 */
export function formatSectionName(section: ArchiveSpawnSection): string {
  return section.label ?? formatChunkId(section.id);
}

/**
 * Describes the share of the file a section takes.
 *
 * @param section - Section of the set.
 * @param size - Size of the whole file in bytes.
 * @returns Rounded percentage, or null for a share below {@link NOTABLE_SHARE} or an empty file.
 */
export function describeSectionWeight(section: ArchiveSpawnSection, size: number): string | null {
  if (!size) {
    return null;
  }

  const share: number = section.size / size;

  return share < NOTABLE_SHARE ? null : `${Math.round(share * 100)}% of the file`;
}
