import { formatNumber } from "@xrf/format";
import { ArchiveShaderCompilerShader } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the baking values of a compiler shader.
 *
 * @param shader - Shader to describe.
 * @returns Lightmap density, vertex translucency and vertex ambient.
 */
export function describeBaking(shader: ArchiveShaderCompilerShader): string {
  const density: string = formatNumber(shader.lightmapDensity, 2);
  const translucency: string = formatNumber(shader.vertexTranslucency, 2);
  const ambient: string = formatNumber(shader.vertexAmbient, 2);

  return `density ${density} · translucency ${translucency} · ambient ${ambient}`;
}

/**
 * Describes the compiler flags of a shader.
 *
 * @param shader - Shader to describe.
 * @returns Flags that are set, or a phrase for a shader without any.
 */
export function describeCompilerFlags(shader: ArchiveShaderCompilerShader): string {
  return shader.flags.length ? shader.flags.join(", ") : "Neither collides nor is drawn";
}
