import { ArchiveLevelEnvModifier } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the weather values an override mixes in.
 *
 * @param modifier - Override to describe.
 * @returns Names in the order of the flag word, or a phrase for an override without any.
 */
export function describeMixedParameters(modifier: ArchiveLevelEnvModifier): string {
  return modifier.usedParameters.length ? modifier.usedParameters.join(", ") : "Nothing at all";
}
