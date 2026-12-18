import { TextureDescription, TextureDescriptorForm } from "@xrf/ipc/types/xrf-editor-textures";

/**
 * The form to edit for a described texture, shaped by the file beside it.
 *
 * @param description - What the backend answered for the texture.
 * @returns Its descriptor's fields, or the SDK's new descriptor where it has none, sized as its DDS header says.
 */
export function toEditableForm(description: TextureDescription): TextureDescriptorForm {
  const shape = description.base?.shape ?? null;
  // The backend's own for a texture with no descriptor: `ThmFile::new_texture`, the defaults the SDK authors with.
  const form: TextureDescriptorForm = description.form;

  // The DDS header is the authority on the size; a save copies it into the descriptor.
  return shape ? { ...form, height: shape.height, width: shape.width } : form;
}
