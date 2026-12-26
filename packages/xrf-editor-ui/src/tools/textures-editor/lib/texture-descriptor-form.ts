import { TextureDescription, TextureDescriptorForm } from "@xrf/ipc/types/xrf-editor-textures";

/**
 * Creates the editable form of a texture's descriptor, with the size from its DDS header.
 *
 * @param description - Texture as the backend resolved it.
 * @returns Fields of the descriptor, or the SDK's defaults when the texture has none.
 */
export function toEditableForm(description: TextureDescription): TextureDescriptorForm {
  const shape = description.base?.shape ?? null;
  // Without a descriptor the backend sends the SDK's defaults, from `ThmFile::new_texture`.
  const form: TextureDescriptorForm = description.form;

  // The size in the DDS header is authoritative, and a save copies it into the descriptor.
  return shape ? { ...form, height: shape.height, width: shape.width } : form;
}
