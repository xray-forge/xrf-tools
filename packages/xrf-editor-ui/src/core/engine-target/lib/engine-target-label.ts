import { XrayEngine, XrayEngineEvidence, XrayEngineResolution } from "@xrf/ipc/types/xrf-engine-target";
import { Nullable } from "@xrf/types";

const ENGINE_LABELS: Record<XrayEngine, string> = {
  extended: "Extended",
  vanilla: "Vanilla",
};

const EVIDENCE_LABELS: Record<XrayEngineEvidence, string> = {
  atmosfearCycles: "Atmosfear weather cycles found",
  extendedExecutables: "extended engine executables found",
  extendedFsgame: "Warfare presets in fsgame.ltx found",
  named: "named",
  noSigns: "no extended engine signs",
};

/**
 * Returns the display name of an engine.
 */
export function getEngineLabel(engine: XrayEngine): string {
  return ENGINE_LABELS[engine];
}

/**
 * Formats an engine and the evidence for it, as in `Extended (extended engine executables found)`.
 */
export function describeEngineResolution(resolution: XrayEngineResolution): string {
  return `${getEngineLabel(resolution.engine)} (${EVIDENCE_LABELS[resolution.evidence]})`;
}

/**
 * Formats what Auto means for the roots, as in `Auto: Vanilla (no extended engine signs)`.
 *
 * @param detection - Detected engine, or null before detection answers or after it fails.
 * @param isDetecting - Whether detection is still running.
 */
export function toAutoEngineLabel(detection: Nullable<XrayEngineResolution>, isDetecting: boolean): string {
  if (isDetecting) {
    return "Auto: detecting";
  }

  return detection ? `Auto: ${describeEngineResolution(detection)}` : "Auto";
}
