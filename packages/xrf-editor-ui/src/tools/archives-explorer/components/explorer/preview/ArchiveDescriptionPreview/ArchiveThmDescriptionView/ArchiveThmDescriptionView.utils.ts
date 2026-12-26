import { ABSENT_VALUE } from "@xrf/format";
import { ArchiveThmDetail, ArchiveThmTexture } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";

import { NOT_DECLARED } from "../ArchiveDescriptionPreview.utils";

/**
 * Value of `ECustomThumbnail` for a texture. The other three name files these tools do not read.
 */
const THUMBNAIL_TYPE_TEXTURE: number = 1;

/**
 * Describes the size and format of the texture beside a descriptor.
 *
 * @param texture - Described texture.
 * @returns Size, format and mip count, a phrase for an unreadable header, or a placeholder without a texture.
 */
export function describeTextureShape(texture: ArchiveThmTexture): string {
  const { shape } = texture;

  if (!shape) {
    return texture.reference.entry ? "Its header could not be read" : ABSENT_VALUE;
  }

  return `${shape.width} × ${shape.height} · ${shape.format} · ${shape.mipmapLevels} mip${shape.mipmapLevels === 1 ? "" : "s"}`;
}

/**
 * Describes the flags that apply a detail texture, as the SDK names them.
 *
 * @param detail - Detail texture of the descriptor.
 * @returns Flags that are set, or a phrase for a detail texture the engine ignores.
 */
export function describeDetailUsage(detail: ArchiveThmDetail): string {
  return detail.enabledBy.length ? detail.enabledBy.join(" and ") : "Neither flag; the engine reads past it";
}

/**
 * Describes the kind of asset a thumbnail file belongs to.
 *
 * @param thumbnailType - Declared value, or null for none.
 * @returns Name of the kind, the raw value for an unnamed one, or {@link NOT_DECLARED}.
 */
export function describeThumbnailType(thumbnailType: Nullable<number>): string {
  if (thumbnailType === null) {
    return NOT_DECLARED;
  }

  return thumbnailType === THUMBNAIL_TYPE_TEXTURE ? "Texture" : String(thumbnailType);
}
