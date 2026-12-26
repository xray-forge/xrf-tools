import { ARCHIVE_READ_POLICY, ArchiveReadPolicy } from "@xrf/ipc/types/xrf-archive";
import { EXrayExtension, XrayExtension } from "@xrf/ipc/types/xrf-extension";
import { getFoldedFileExtension } from "@xrf/path";

import { IArchiveEntry } from "./entry";

/**
 * Kind of preview an entry gets, or the size limit that prevents one.
 */
export type TArchivePreviewSupport =
  | { kind: "supported" }
  | { kind: "texture" }
  | { kind: "image" }
  | { kind: "audio" }
  | { kind: "model" }
  | { kind: "description" }
  | { kind: "too-large"; maximumSize: number };

/**
 * Classifies the preview of an entry by its extension and size.
 *
 * @param descriptor - Entry to classify.
 * @param policy - Extensions and size limits, by default those generated from the backend.
 * @returns Kind of preview, or `too-large` with the limit in bytes.
 */
export function getArchivePreviewSupport(
  descriptor: IArchiveEntry,
  policy: ArchiveReadPolicy = ARCHIVE_READ_POLICY
): TArchivePreviewSupport {
  // Policy extensions are lower case.
  const extension: string = getFoldedFileExtension(descriptor.name);

  // Models are read through the asset roots, so no size limit applies.
  if (extension === EXrayExtension.OGF) {
    return { kind: "model" };
  }

  // Limits apply to the unpacked size.
  if (policy.audioExtensions.some((candidate: XrayExtension) => candidate === extension)) {
    return descriptor.sizeReal > policy.maximumAudioSize
      ? { kind: "too-large", maximumSize: policy.maximumAudioSize }
      : { kind: "audio" };
  }

  if (policy.textureExtensions.some((candidate: XrayExtension) => candidate === extension)) {
    return descriptor.sizeReal > policy.maximumTextureSize
      ? { kind: "too-large", maximumSize: policy.maximumTextureSize }
      : { kind: "texture" };
  }

  if (policy.imageExtensions.some((candidate: XrayExtension) => candidate === extension)) {
    return descriptor.sizeReal > policy.maximumImageSize
      ? { kind: "too-large", maximumSize: policy.maximumImageSize }
      : { kind: "image" };
  }

  if (!policy.textExtensions.some((candidate: XrayExtension) => candidate === extension)) {
    return { kind: "description" };
  }

  if (descriptor.sizeReal > policy.maximumTextSize) {
    return { kind: "too-large", maximumSize: policy.maximumTextSize };
  }

  return { kind: "supported" };
}
