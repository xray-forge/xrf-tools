import {
  ERenderBackend,
  RenderBackend,
  RenderBackendAvailability,
  RenderGpuDescription,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { RenderGpu } from "@xrf/ipc/types/xrf-renderer-core";
import { Nullable } from "@xrf/types";

import { resolveRenderGpu } from "@/core/render/lib/settings/device/render-gpu-choice";

/**
 * Choice without a named backend: the renderer starts on the first that works.
 */
export const RENDER_BACKEND_AUTO = "auto";

/**
 * Graphics API chosen in the settings: one by name, or the first that works.
 */
export type TRenderBackendChoice = typeof RENDER_BACKEND_AUTO | ERenderBackend;

/**
 * Name of each backend, as the settings and the Renderer panel show it.
 */
const RENDER_BACKEND_NAMES: Readonly<Record<RenderBackend, string>> = {
  [ERenderBackend.D3D12]: "Direct3D 12",
  [ERenderBackend.VULKAN]: "Vulkan",
  [ERenderBackend.METAL]: "Metal",
};

/**
 * Short tag of each backend, as a viewport's readout shows it.
 */
const RENDER_BACKEND_TAGS: Readonly<Record<RenderBackend, string>> = {
  [ERenderBackend.D3D12]: "dx",
  [ERenderBackend.VULKAN]: "vk",
  [ERenderBackend.METAL]: "mtl",
};

/**
 * Every choice the settings can hold on any platform, the automatic one first.
 */
const RENDER_BACKEND_CHOICES: ReadonlyArray<TRenderBackendChoice> = [
  RENDER_BACKEND_AUTO,
  ERenderBackend.D3D12,
  ERenderBackend.VULKAN,
  ERenderBackend.METAL,
];

/**
 * Lists the choices to offer: the automatic one, every backend the renderer probed, and the current one even when it
 * was not probed.
 *
 * @param availability - Backends the renderer probed on this machine, or null until then.
 * @param value - Current choice.
 */
export function listRenderBackendChoices(
  availability: Nullable<ReadonlyArray<RenderBackendAvailability>>,
  value: TRenderBackendChoice
): ReadonlyArray<TRenderBackendChoice> {
  return RENDER_BACKEND_CHOICES.filter(
    (choice: TRenderBackendChoice) =>
      choice === RENDER_BACKEND_AUTO ||
      choice === value ||
      Boolean(availability?.some((it: RenderBackendAvailability) => it.backend === choice))
  );
}

/**
 * Parses a stored choice, or returns the automatic one when it is not valid.
 */
export function toRenderBackendChoice(stored: unknown): TRenderBackendChoice {
  return RENDER_BACKEND_CHOICES.find((choice: TRenderBackendChoice) => choice === stored) ?? RENDER_BACKEND_AUTO;
}

/**
 * Returns the backend to request for a choice, or null for the automatic one.
 */
export function toRenderBackend(choice: TRenderBackendChoice): Nullable<ERenderBackend> {
  return choice === RENDER_BACKEND_AUTO ? null : choice;
}

/**
 * Returns whether the renderer can draw with a backend on this machine.
 *
 * @param backend - Backend to check.
 * @param availability - Backends the renderer probed on this machine.
 */
export function isRenderBackendAvailable(
  backend: RenderBackend,
  availability: ReadonlyArray<RenderBackendAvailability>
): boolean {
  return availability.some((it: RenderBackendAvailability) => it.backend === backend && it.gpus.length > 0);
}

/**
 * Returns the backend `XRF_RENDER_BACKEND` names, which overrides the settings, or null when it names none.
 *
 * @param availability - Backends the renderer probed on this machine.
 */
export function getForcedRenderBackend(
  availability: ReadonlyArray<RenderBackendAvailability>
): Nullable<RenderBackend> {
  return availability.find((it: RenderBackendAvailability) => it.isForced)?.backend ?? null;
}

/**
 * Returns the backend the renderer draws with for a choice.
 *
 * That is the backend the environment forces, or else the chosen one, when it is available. Otherwise it is the first
 * available.
 *
 * @param choice - Graphics API chosen in the settings.
 * @param availability - Backends the renderer probed on this machine, in its order.
 * @returns The backend, or null when none is available.
 */
export function resolveRenderBackend(
  choice: TRenderBackendChoice,
  availability: ReadonlyArray<RenderBackendAvailability>
): Nullable<RenderBackend> {
  const asked: Nullable<RenderBackend> = getForcedRenderBackend(availability) ?? toRenderBackend(choice);

  if (asked !== null && isRenderBackendAvailable(asked, availability)) {
    return asked;
  }

  const first: RenderBackendAvailability | undefined = availability.find(
    (it: RenderBackendAvailability) => it.gpus.length > 0
  );

  return first ? first.backend : null;
}

/**
 * Graphics API and GPU the renderer draws with.
 */
export interface IRenderDrawing {
  backend: RenderBackend;
  /** GPU, or null when the API names none. */
  gpu: Nullable<RenderGpuDescription>;
}

/**
 * Returns the graphics API and GPU the renderer draws with for the settings' choice.
 *
 * @param choice - Graphics API chosen in the settings.
 * @param gpu - GPU chosen in the settings, or null for the automatic one.
 * @param availability - Backends the renderer probed on this machine, in its order.
 * @returns API and GPU, or null when no graphics API works here.
 */
export function resolveRenderDrawing(
  choice: TRenderBackendChoice,
  gpu: Nullable<RenderGpu>,
  availability: ReadonlyArray<RenderBackendAvailability>
): Nullable<IRenderDrawing> {
  const backend: Nullable<RenderBackend> = resolveRenderBackend(choice, availability);

  if (backend === null) {
    return null;
  }

  return {
    backend,
    gpu: resolveRenderGpu(
      gpu,
      availability.find((it: RenderBackendAvailability) => it.backend === backend)
    ),
  };
}

/**
 * Formats the names of the graphics API and the GPU.
 */
export function describeRenderDrawing(drawing: IRenderDrawing): string {
  return `${describeRenderBackend(drawing.backend)} on ${drawing.gpu?.name ?? "the GPU"}`;
}

/**
 * Returns the name of a backend.
 */
export function describeRenderBackend(backend: RenderBackend): string {
  return RENDER_BACKEND_NAMES[backend];
}

/**
 * Returns the short tag of a backend.
 */
export function abbreviateRenderBackend(backend: RenderBackend): string {
  return RENDER_BACKEND_TAGS[backend];
}
