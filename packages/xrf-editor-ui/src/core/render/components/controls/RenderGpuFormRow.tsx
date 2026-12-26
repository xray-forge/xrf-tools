import { RenderBackendAvailability, RenderGpuDescription } from "@xrf/ipc/types/xrf-renderer-contract";
import { RenderGpu } from "@xrf/ipc/types/xrf-renderer-core";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ChoiceFormRow, IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { ReactElement } from "react";

import { resolveRenderBackend, TRenderBackendChoice } from "@/core/render/lib/settings/device/render-backend-choice";
import {
  describeRenderGpu,
  fromRenderGpuKey,
  RENDER_GPU_AUTO,
  resolveRenderGpu,
  toRenderGpuKey,
  TRenderGpuKey,
} from "@/core/render/lib/settings/device/render-gpu-choice";

/**
 * Describes the GPU in use, and why it differs from the choice.
 *
 * @param gpu - GPU chosen in the settings, or null for the automatic one.
 * @param backend - Graphics API in use, as the renderer probed it; undefined until then.
 */
function describeGpuChoice(gpu: Nullable<RenderGpu>, backend: RenderBackendAvailability | undefined): string {
  const lead: string =
    "The GPU every viewport draws on. Auto takes the graphics API's high-performance GPU; changing it restarts " +
    "the renderer and streams the level in again.";
  const drawn: Nullable<RenderGpuDescription> = resolveRenderGpu(gpu, backend);

  if (backend === undefined || drawn === null) {
    return lead;
  }

  const drawnOn: string = `Drawing on ${describeRenderGpu(drawn)}.`;

  return gpu !== null && toRenderGpuKey(gpu) !== toRenderGpuKey(drawn.gpu)
    ? `${lead} The chosen GPU is not available, so the renderer uses the automatic one. ${drawnOn}`
    : `${lead} ${drawnOn}`;
}

export interface IRenderGpuFormRowProps extends BaseComponentProps {
  /** GPU chosen in the settings, or null for the automatic one. */
  value: Nullable<RenderGpu>;
  /** Graphics API chosen in the settings, which decides the GPUs offered. */
  backend: TRenderBackendChoice;
  /** Backends the renderer probed on this machine, or null until then. */
  availability: Nullable<ReadonlyArray<RenderBackendAvailability>>;
  onChange: (gpu: Nullable<RenderGpu>) => void;
}

/**
 * Settings row that chooses the GPU, from those the graphics API in use can draw on.
 *
 * The description says when the chosen GPU is missing and the renderer fell back.
 */
export function RenderGpuFormRow({
  "data-testid": dataTestId = "render-gpu-form-row",
  id,
  className,
  value,
  backend,
  availability,
  onChange,
}: IRenderGpuFormRowProps): ReactElement {
  const drawn: RenderBackendAvailability | undefined =
    availability === null
      ? undefined
      : availability.find(
          (it: RenderBackendAvailability) => it.backend === resolveRenderBackend(backend, availability)
        );
  const gpus: ReadonlyArray<RenderGpuDescription> = drawn?.gpus ?? [];
  const options: ReadonlyArray<IChoiceFormRowOption<TRenderGpuKey>> = [
    { label: "Auto", value: RENDER_GPU_AUTO },
    ...gpus.map((it: RenderGpuDescription) => ({ label: it.name, value: toRenderGpuKey(it.gpu) })),
  ];

  return (
    <ChoiceFormRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"GPU"}
      description={describeGpuChoice(value, drawn)}
      options={options}
      value={toRenderGpuKey(value)}
      onChange={(key: TRenderGpuKey) => onChange(fromRenderGpuKey(key, gpus))}
    />
  );
}
