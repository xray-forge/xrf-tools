import {
  EXraySurfaceDeclaration,
  XraySurfaceDeclaration,
  XraySurfaceDescriptor,
} from "@xrf/ipc/types/xrf-material-xray-import";
import { Nullable } from "@xrf/types";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ELevelFindingRule } from "@/tools/level-viewer/lib/findings/level-finding-rule";

/**
 * Lists the shader table entries that are drawn without their shader.
 *
 * @param surfaces - Resolved shader table of the level, in its order.
 * @returns Rows that name the entry by its index.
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

/**
 * Describes the problem of one declaration, or returns null without one.
 */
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
