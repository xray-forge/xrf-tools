/**
 * Records a build kind as the binary's initialization script does.
 *
 * @param kind - Value to record, or undefined to remove it.
 */
export function setMockBuildKind(kind: string | undefined): void {
  if (kind === undefined) {
    resetMockBuildKind();
  } else {
    Object.defineProperty(window, "__XRF_BUILD_KIND__", { configurable: true, value: kind });
  }
}

/**
 * Removes the recorded build kind, as on a page no binary hosts.
 */
export function resetMockBuildKind(): void {
  Reflect.deleteProperty(window, "__XRF_BUILD_KIND__");
}
