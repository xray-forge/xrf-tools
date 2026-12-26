import { EBuildKind } from "@xrf/ipc/types/xrf-build-info";
import { Maybe } from "@xrf/types";

/**
 * Returns the build kind the binary recorded in the document, or `LOCAL` when no binary hosts the page.
 */
export function getBuildKind(): EBuildKind {
  const recorded: Maybe<string> = typeof window === "undefined" ? undefined : window.__XRF_BUILD_KIND__;

  return Object.values(EBuildKind).find((kind) => kind === recorded) ?? EBuildKind.LOCAL;
}
