import { RenderBackend, RenderBackendAvailability } from "@xrf/ipc/types/xrf-renderer-contract";
import { RenderGpu } from "@xrf/ipc/types/xrf-renderer-core";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ChoiceFormRow, IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { ReactElement } from "react";

import {
  describeRenderBackend,
  describeRenderDrawing,
  getForcedRenderBackend,
  IRenderDrawing,
  isRenderBackendAvailable,
  listRenderBackendChoices,
  RENDER_BACKEND_AUTO,
  resolveRenderDrawing,
  TRenderBackendChoice,
} from "@/core/render/lib/settings/device/render-backend-choice";

/**
 * Describes the graphics API and GPU in use, and why they differ from the choice.
 *
 * @param value - Graphics API chosen in the settings.
 * @param gpu - GPU chosen in the settings, or null for the automatic one.
 * @param availability - Backends the renderer probed on this machine, or null until then.
 */
function describeBackendChoice(
  value: TRenderBackendChoice,
  gpu: Nullable<RenderGpu>,
  availability: Nullable<ReadonlyArray<RenderBackendAvailability>>
): string {
  const lead: string =
    "The API every viewport draws with. Auto takes the first that works; moving to another API restarts the " +
    "renderer and reads the level in again.";

  if (availability === null) {
    return lead;
  }

  const drawing: Nullable<IRenderDrawing> = resolveRenderDrawing(value, gpu, availability);

  if (drawing === null) {
    return `${lead} No graphics API works on this machine.`;
  }

  const drawn: RenderBackend = drawing.backend;
  const drawnOn: string = `Drawing with ${describeRenderDrawing(drawing)}.`;
  const forced: Nullable<RenderBackend> = getForcedRenderBackend(availability);

  if (forced !== null) {
    return forced === drawn
      ? `${lead} XRF_RENDER_BACKEND overrides this choice with ${describeRenderBackend(forced)}. ${drawnOn}`
      : `${lead} XRF_RENDER_BACKEND asks for ${describeRenderBackend(forced)}, but it is not available here, so the ` +
          `renderer fell back. ${drawnOn}`;
  }

  if (value !== RENDER_BACKEND_AUTO && value !== drawn) {
    return `${lead} ${describeRenderBackend(value)} is not available here, so the renderer fell back. ${drawnOn}`;
  }

  return `${lead} ${drawnOn}`;
}

export interface IRenderBackendFormRowProps extends BaseComponentProps {
  /** Graphics API chosen in the settings. */
  value: TRenderBackendChoice;
  /** GPU chosen in the settings, or null for the automatic one. */
  gpu: Nullable<RenderGpu>;
  /** Backends the renderer probed on this machine, or null until then. */
  availability: Nullable<ReadonlyArray<RenderBackendAvailability>>;
  onChange: (choice: TRenderBackendChoice) => void;
}

/**
 * Settings row that chooses the graphics API.
 *
 * An API that does not work on this machine is greyed out. The description says when the renderer fell back to another.
 */
export function RenderBackendFormRow({
  "data-testid": dataTestId = "render-backend-form-row",
  id,
  className,
  value,
  gpu,
  availability,
  onChange,
}: IRenderBackendFormRowProps): ReactElement {
  const options: ReadonlyArray<IChoiceFormRowOption<TRenderBackendChoice>> = listRenderBackendChoices(
    availability,
    value
  ).map((choice: TRenderBackendChoice) =>
    choice === RENDER_BACKEND_AUTO
      ? { label: "Auto", value: choice }
      : {
          isDisabled: availability !== null && !isRenderBackendAvailable(choice, availability),
          label: describeRenderBackend(choice),
          value: choice,
        }
  );

  return (
    <ChoiceFormRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Graphics API"}
      description={describeBackendChoice(value, gpu, availability)}
      options={options}
      value={value}
      onChange={onChange}
    />
  );
}
