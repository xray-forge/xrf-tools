import { LevelStepTiming } from "@xrf/ipc/types/xrf-asset-pipeline";
import {
  ELevelCompileStepRun,
  ERayTraceDevice,
  LevelCompileReport,
  LevelCompileStep,
  LevelCompileStepReport,
} from "@xrf/ipc/types/xrf-level-compiler";
import { Nullable } from "@xrf/types";
import { ICommandResultStat } from "@xrf/ui/command-result";

/** A device that traced a compile's rays, and the steps it traced for. */
export interface IRayTraceUse {
  /** The device as a sentence names it: the GPU's name, or "the CPU". */
  device: string;
  steps: Array<LevelCompileStep>;
  /** Why the CPU traced in a GPU's place, none where it did not. */
  fallback: Nullable<string>;
}

/**
 * @param steps - The steps a compile ran, of one level or of many.
 * @returns Each device that traced their rays with the steps it traced for, in the order they first ran; none where no
 *   step traced any.
 */
export function listRayTraceUses(
  steps: ReadonlyArray<Pick<LevelStepTiming, "step" | "tracedOn">>
): Array<IRayTraceUse> {
  const uses: Array<IRayTraceUse> = [];

  for (const { step, tracedOn } of steps) {
    if (!tracedOn) {
      continue;
    }

    const device: string = tracedOn.kind === ERayTraceDevice.GPU ? tracedOn.name : "the CPU";
    const fallback: Nullable<string> = tracedOn.kind === ERayTraceDevice.CPU ? tracedOn.fallback : null;
    const known: IRayTraceUse | undefined = uses.find((use) => use.device === device && use.fallback === fallback);

    if (!known) {
      uses.push({ device, steps: [step], fallback });
    } else if (!known.steps.includes(step)) {
      known.steps.push(step);
    }
  }

  return uses;
}

/**
 * @param compile - What a level's compile ran, none where none ran.
 * @returns Each device that traced its rays, as `listRayTraceUses` names them.
 */
export function listReportRayTraceUses(compile: Nullable<LevelCompileReport>): Array<IRayTraceUse> {
  return listRayTraceUses(
    (compile?.steps ?? []).map(({ step, run }: LevelCompileStepReport) => ({
      step,
      tracedOn: run.kind === ELevelCompileStepRun.GEOMETRY_COMPILER ? null : run.tracedOn,
    }))
  );
}

/**
 * @param uses - The devices that traced a compile's rays.
 * @returns Whether the CPU traced any in a GPU's place.
 */
export function hasRayTraceFallback(uses: ReadonlyArray<IRayTraceUse>): boolean {
  return uses.some((use: IRayTraceUse) => use.fallback !== null);
}

/**
 * @param use - A device that traced a compile's rays.
 * @returns The sentence a notification names it by, with why no GPU did.
 */
export function describeRayTraceUse(use: IRayTraceUse): string {
  const traced: string = `Rays traced on ${use.device} (${use.steps.join(", ")})`;

  return use.fallback === null ? `${traced}.` : `${traced}, as no GPU could: ${use.fallback}`;
}

/**
 * @param uses - The devices that traced a compile's rays.
 * @returns The stat a result names them by, none where no ray was traced.
 */
export function getRayTraceStats(uses: ReadonlyArray<IRayTraceUse>): Array<ICommandResultStat> {
  if (uses.length === 0) {
    return [];
  }

  return [
    {
      label: "traced rays",
      value: [...new Set(uses.map((use: IRayTraceUse) => use.device))].join(", "),
      tone: hasRayTraceFallback(uses) ? "warning" : undefined,
    },
  ];
}
