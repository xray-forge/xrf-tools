import { RenderBackendAvailability, RenderGpuDescription } from "@xrf/ipc/types/xrf-renderer-contract";
import { RenderGpu } from "@xrf/ipc/types/xrf-renderer-core";
import { Nullable } from "@xrf/types";

/**
 * Row value of the automatic GPU, the graphics API's high-performance one.
 */
export const RENDER_GPU_AUTO = "auto";

/**
 * Key of a GPU in the settings row: `RENDER_GPU_AUTO`, or `vendor:device`.
 */
export type TRenderGpuKey = string;

/**
 * Parses a stored GPU choice.
 *
 * @param stored - Stored value, parsed from JSON.
 * @returns The GPU, or null for the automatic one, also when the value is not valid.
 */
export function toRenderGpuChoice(stored: unknown): Nullable<RenderGpu> {
  if (typeof stored !== "object" || stored === null) {
    return null;
  }

  const { vendor, device } = stored as Partial<RenderGpu>;

  return Number.isInteger(vendor) && Number.isInteger(device) ? { vendor: vendor!, device: device! } : null;
}

/**
 * Returns the settings row's key of a GPU.
 *
 * @param gpu - GPU, or null for the automatic one.
 */
export function toRenderGpuKey(gpu: Nullable<RenderGpu>): TRenderGpuKey {
  return gpu === null ? RENDER_GPU_AUTO : `${gpu.vendor}:${gpu.device}`;
}

/**
 * Returns the GPU a key names, or null for the automatic one.
 *
 * @param key - Key of the settings row.
 * @param gpus - GPUs the row offers.
 */
export function fromRenderGpuKey(key: TRenderGpuKey, gpus: ReadonlyArray<RenderGpuDescription>): Nullable<RenderGpu> {
  return gpus.find((it: RenderGpuDescription) => toRenderGpuKey(it.gpu) === key)?.gpu ?? null;
}

/**
 * Returns the GPU the renderer uses for a choice: the chosen one if the backend has it, or else the automatic one,
 * listed first.
 *
 * @param choice - GPU chosen in the settings, or null for the automatic one.
 * @param availability - Backend as the renderer probed it.
 * @returns The GPU, or null when the backend has none.
 */
export function resolveRenderGpu(
  choice: Nullable<RenderGpu>,
  availability: RenderBackendAvailability | undefined
): Nullable<RenderGpuDescription> {
  const gpus: ReadonlyArray<RenderGpuDescription> = availability?.gpus ?? [];

  return gpus.find((it: RenderGpuDescription) => toRenderGpuKey(it.gpu) === toRenderGpuKey(choice)) ?? gpus[0] ?? null;
}

/**
 * Formats the name of a GPU, with its driver when the API reports one.
 */
export function describeRenderGpu(gpu: RenderGpuDescription): string {
  return gpu.driver ? `${gpu.name}, driver ${gpu.driver}` : gpu.name;
}
