import { TextureDescriptorForm, TextureTypeChange } from "@xrf/ipc/types/xrf-editor-textures";

/**
 * Descriptor fields that a change of texture type writes.
 */
export type ITextureTypePatch = Pick<TextureDescriptorForm, "textureType" | "flags" | "format" | "mipFilter">;

/**
 * Returns the fields to write for a new texture type, as the SDK's editor changes them.
 *
 * A normal map gets mip maps and a Kaiser filter. A terrain loses its mip maps and is lit implicitly. Both drop the
 * flags that only the converter's colour path reads. A type without a listed change is stored alone.
 *
 * @param form - Descriptor as edited so far.
 * @param textureType - Number of the new type.
 * @param changes - Changes of each type, from the backend's vocabulary.
 * @returns The fields to write, always with the type.
 */
export function withTextureType(
  form: ITextureTypePatch,
  textureType: number,
  changes: ReadonlyArray<TextureTypeChange>
): ITextureTypePatch {
  const change: TextureTypeChange | undefined = changes.find(
    (candidate: TextureTypeChange) => candidate.textureType === textureType
  );

  if (!change) {
    return { ...form, textureType };
  }

  return {
    textureType,
    // Unsigned, since the backend reads a `u32` and a set top bit would be sent as a negative number.
    flags: ((form.flags & ~change.clearedFlags) | change.setFlags) >>> 0,
    format: change.format ?? form.format,
    mipFilter: change.mipFilter ?? form.mipFilter,
  };
}
