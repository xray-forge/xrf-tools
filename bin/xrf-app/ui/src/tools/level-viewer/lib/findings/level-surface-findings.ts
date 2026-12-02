import { EXraySurfaceDeclaration, XraySurfaceDeclaration, XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material";
import { Nullable } from "@xrf/types";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ELevelFindingRule } from "@/tools/level-viewer/lib/findings/level-finding-rule";

/**
 * The shader table entries the library answered nothing useful for.
 *
 * @param surfaces - The level's resolved shader table, in its own order.
 * @returns The rows, each naming the entry by its index.
 */
export function listSurfaceFindings(surfaces: ReadonlyArray<XraySurfaceDescriptor>): Array<IEditorFinding> {
  const findings: Array<IEditorFinding> = [];

  surfaces.forEach((surface: XraySurfaceDescriptor, index: number) => {
    const message: Nullable<string> = describeDeclaration(surface.declaration);

    if (message) {
      findings.push({ message, rule: ELevelFindingRule.SURFACE, subject: `shader table entry ${index}` });
    }
  });

  return findings;
}

/** What is wrong with one declaration, or null for one that is not wrong. */
function describeDeclaration(declaration: XraySurfaceDeclaration): Nullable<string> {
  switch (declaration.kind) {
    case EXraySurfaceDeclaration.NO_LIBRARY:
      return "No shaders.xr in any searched root, so no surface of this level could be described";

    case EXraySurfaceDeclaration.UNREADABLE:
      return `The shader library could not be read: ${declaration.reason}`;

    case EXraySurfaceDeclaration.UNDEFINED:
      return "The shader library holds no blender of that name, so the surface is drawn opaque";

    case EXraySurfaceDeclaration.UNMODELLED:
      return `Blender class '${declaration.class}' is not modelled, so the surface is drawn opaque`;

    default:
      return null;
  }
}
