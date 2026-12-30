import { LevelStepTiming } from "@xrf/ipc/types/xray-asset-pipeline";
import {
  ELevelCompileStepRun,
  ERayTraceDevice,
  LevelCompileReport,
  LevelCompileStep,
  LevelCompileStepReport,
} from "@xrf/ipc/types/xray-level-compiler";
import { Nullable } from "@xrf/types";
import { ICommandResultStat } from "@xrf/ui/command-result";

/**
 * Device that traced rays of a compile, with the steps it traced for.
 */
export interface IRayTraceUse {
  /** Device name for use in a sentence: the GPU's name, or "the CPU". */
  device: string;
  steps: Array<LevelCompileStep>;
  /** Reason the CPU traced instead of a GPU, or null when there was no fallback. */
  fallback: Nullable<string>;
}

/**
 * Groups compile steps by the device that traced their rays.
 *
 * @param steps - Compile steps of one or several levels.
 * @returns Devices in the order they first ran, without the steps that traced no rays.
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
 * Groups the steps of a compile report by the device that traced their rays.
 *
 * @param compile - Compile report, or null when no compile ran.
 * @returns Devices as `listRayTraceUses` returns them.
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
 * Returns whether the CPU traced any rays instead of a GPU.
 */
export function hasRayTraceFallback(uses: ReadonlyArray<IRayTraceUse>): boolean {
  return uses.some((use: IRayTraceUse) => use.fallback !== null);
}

/**
 * Describes a device and its steps in one sentence, with the reason for a CPU fallback.
 */
export function describeRayTraceUse(use: IRayTraceUse): string {
  const traced: string = `Rays traced on ${use.device} (${use.steps.join(", ")})`;

  return use.fallback === null ? `${traced}.` : `${traced}, as no GPU could: ${use.fallback}`;
}

/**
 * Returns the result stat that names the devices, or an empty list when no ray was traced.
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
