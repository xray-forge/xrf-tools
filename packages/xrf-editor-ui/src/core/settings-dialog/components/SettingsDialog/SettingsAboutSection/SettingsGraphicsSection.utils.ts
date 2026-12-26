import { RenderBackendAvailability, RenderGpuDescription, RenderLibraries } from "@xrf/ipc/types/xrf-renderer-contract";
import { RenderGpu } from "@xrf/ipc/types/xrf-renderer-core";
import { Nullable } from "@xrf/types";

import {
  describeRenderBackend,
  describeRenderDrawing,
  getForcedRenderBackend,
  IRenderDrawing,
  RENDER_BACKEND_AUTO,
  resolveRenderDrawing,
  TRenderBackendChoice,
} from "@/core/render/lib/settings/device/render-backend-choice";
import { describeRenderGpu } from "@/core/render/lib/settings/device/render-gpu-choice";

import { IAboutRow } from "./about-row";

/**
 * Attribution that NVIDIA's DLSS licence requires in the About box.
 */
export const DLSS_ATTRIBUTION: string =
  "Upscaling and ray reconstruction by NVIDIA DLSS. NVIDIA and DLSS are trademarks and/or registered trademarks of " +
  "NVIDIA Corporation in the U.S. and other countries.";

/**
 * Describes the GPUs of one graphics API.
 *
 * @param backend - Graphics API as the renderer probed it.
 * @returns Every GPU it can use with its driver, or the reason it is unavailable.
 */
function describeAvailability(backend: RenderBackendAvailability): string {
  if (backend.gpus.length === 0) {
    return `Not available: ${backend.reason ?? "no adapter"}`;
  }

  return backend.gpus.map((it: RenderGpuDescription) => describeRenderGpu(it)).join("; ");
}

/**
 * Describes the graphics API and GPU in use.
 *
 * @param choice - Graphics API chosen in the settings.
 * @param gpu - GPU chosen in the settings, or null for the automatic one.
 * @param availability - Each graphics API as the renderer probed it.
 * @returns The API and GPU, and why the API was picked when the user did not choose it.
 */
function describeDrawing(
  choice: TRenderBackendChoice,
  gpu: Nullable<RenderGpu>,
  availability: ReadonlyArray<RenderBackendAvailability>
): string {
  const drawing: Nullable<IRenderDrawing> = resolveRenderDrawing(choice, gpu, availability);

  if (drawing === null) {
    return "No graphics API works on this machine";
  }

  const drawn: string = describeRenderDrawing(drawing);

  if (getForcedRenderBackend(availability) === drawing.backend) {
    return `${drawn}, set by XRF_RENDER_BACKEND`;
  }

  return choice === RENDER_BACKEND_AUTO ? `${drawn}, chosen automatically` : drawn;
}

/**
 * Describes the machine's graphics.
 *
 * @param choice - Graphics API chosen in the settings.
 * @param gpu - GPU chosen in the settings, or null for the automatic one.
 * @param availability - Each graphics API as the renderer probed it, or null until it answers.
 * @param libraries - Graphics libraries the renderer ships with, or null until it answers.
 * @returns Rows for the known facts, in display order.
 */
export function describeGraphics(
  choice: TRenderBackendChoice,
  gpu: Nullable<RenderGpu>,
  availability: Nullable<ReadonlyArray<RenderBackendAvailability>>,
  libraries: Nullable<RenderLibraries>
): Array<IAboutRow> {
  const rows: Array<IAboutRow> = [];

  if (availability !== null) {
    rows.push(
      ...availability.map((it: RenderBackendAvailability) => ({
        label: describeRenderBackend(it.backend),
        value: describeAvailability(it),
      })),
      { label: "Drawing with", value: describeDrawing(choice, gpu, availability) }
    );
  }

  if (libraries !== null) {
    rows.push({ label: "DLSS", value: libraries.dlss ?? "Not in this build" });
  }

  return rows;
}
