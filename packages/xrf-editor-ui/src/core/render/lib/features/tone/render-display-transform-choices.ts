import { ERenderDisplayTransform, RenderDisplayTransform } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

/**
 * Options of the display transform.
 */
export const RENDER_DISPLAY_TRANSFORM_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderDisplayTransform>> = [
  { label: "Extended Reinhard", value: ERenderDisplayTransform.EXTENDED_REINHARD },
  { label: "AgX", value: ERenderDisplayTransform.AGX },
  { label: "PBR Neutral", value: ERenderDisplayTransform.PBR_NEUTRAL },
];
