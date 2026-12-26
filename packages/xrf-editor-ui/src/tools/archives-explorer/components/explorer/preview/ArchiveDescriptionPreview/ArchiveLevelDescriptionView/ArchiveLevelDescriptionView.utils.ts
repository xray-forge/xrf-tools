import {
  ArchiveDescribeScope,
  ArchiveLevelShader,
  EArchiveDescribeScope,
  EArchiveReferenceStatus,
} from "@xrf/ipc/types/xrf-editor-archives";
import { assertExhaustive, Nullable } from "@xrf/types";

/**
 * Describes the result of looking up a shader name in the shader library.
 *
 * @param shader - Shader name of the surface.
 * @param scope - Volumes or world that the lookup searched.
 * @returns Reason the name did not resolve, or null when it did.
 */
export function describeShaderStatus(shader: ArchiveLevelShader, scope: ArchiveDescribeScope): Nullable<string> {
  switch (shader.status) {
    case EArchiveReferenceStatus.PRESENT:
      return null;
    case EArchiveReferenceStatus.ABSENT:
      return "Not defined by the shader library";
    case EArchiveReferenceStatus.UNKNOWN:
      return scope.kind === EArchiveDescribeScope.WORLD
        ? "No shader library in the mounted tree to ask"
        : "No shader library in these volumes to ask";
    default:
      return assertExhaustive(shader.status);
  }
}
