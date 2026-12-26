import { ERenderTraceSize, RenderTraceSize } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

const RENDER_TRACE_SIZE_NAMES: Readonly<Record<RenderTraceSize, string>> = {
  [ERenderTraceSize.HALF]: "Half",
  [ERenderTraceSize.FULL]: "Full",
};

/**
 * Returns the label of a trace size.
 */
export function describeRenderTraceSize(size: RenderTraceSize): string {
  return RENDER_TRACE_SIZE_NAMES[size];
}

/**
 * Options of the trace size, cheapest first: half the frame each way, then the frame's own.
 */
export const RENDER_TRACE_SIZE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderTraceSize>> = Object.values(
  ERenderTraceSize
).map((value: RenderTraceSize) => ({ label: describeRenderTraceSize(value), value }));
