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
 * @param engine - An engine.
 * @returns Its name as a person reads it.
 */
export function getEngineLabel(engine: XrayEngine): string {
  return ENGINE_LABELS[engine];
}

/**
 * @param resolution - An engine and what decided it.
 * @returns Both in one line, `Extended (extended engine executables found)`.
 */
export function describeEngineResolution(resolution: XrayEngineResolution): string {
  return `${getEngineLabel(resolution.engine)} (${EVIDENCE_LABELS[resolution.evidence]})`;
}

/**
 * @param detection - What detection found, or null before it answered or where it could not.
 * @param isDetecting - Whether detection is still running.
 * @returns What Auto means for the roots: `Auto: Vanilla (no extended engine signs)`.
 */
export function toAutoEngineLabel(detection: Nullable<XrayEngineResolution>, isDetecting: boolean): string {
  if (isDetecting) {
    return "Auto: detecting";
  }

  return detection ? `Auto: ${describeEngineResolution(detection)}` : "Auto";
}
