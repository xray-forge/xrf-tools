import { EXrayAssetContainer, XrayAssetContainer } from "@xrf/ipc/types/xrf-vfs";
import { LOGICAL_PATH_SEPARATOR } from "@xrf/path";

/**
 * Describes where a located asset is stored, in one line.
 *
 * @param container - Container the backend found the asset in.
 * @returns The host path of a loose file, or of the volume that holds a packed one.
 */
export function describeAssetContainer(container: XrayAssetContainer): string {
  return container.kind === EXrayAssetContainer.DIRECTORY
    ? `${container.root}${LOGICAL_PATH_SEPARATOR}${container.relativePath}`
    : container.path;
}

/**
 * Returns the source a container belongs to, as a statistics report names it.
 *
 * @param container - Container the backend found the asset in.
 * @returns The path of the source's root directory or volume.
 */
export function getAssetContainerSource(container: XrayAssetContainer): string {
  return container.kind === EXrayAssetContainer.DIRECTORY ? container.root : container.path;
}

/**
 * Returns whether a located asset is a loose file rather than packed into a volume.
 *
 * @param container - Container the backend found the asset in.
 */
export function isLooseContainer(container: XrayAssetContainer): boolean {
  return container.kind === EXrayAssetContainer.DIRECTORY;
}
