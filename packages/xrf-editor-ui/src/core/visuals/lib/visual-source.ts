import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { assertExhaustive } from "@xrf/types";

/**
 * Returns the label of a visual's source.
 *
 * @param source - Source to describe.
 * @returns Path of a file, or the logical path of an asset, which can be inside a volume.
 */
export function describeVisualSource(source: AssetSource): string {
  switch (source.kind) {
    case EAssetSource.FILE:
      return source.path;

    case EAssetSource.ASSET:
      return source.logicalPath;

    default:
      return assertExhaustive(source);
  }
}
