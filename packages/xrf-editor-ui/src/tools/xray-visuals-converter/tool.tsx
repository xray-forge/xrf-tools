import { SwapHorizIcon } from "@xrf/ui/icons/swap-horiz";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_VISUALS_CONVERTER_HELP } from "./help";

export const XRAY_VISUALS_CONVERTER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Convert models and animations between game and editable formats",
    group: EToolGroupId.VISUALS,
    help: XRAY_VISUALS_CONVERTER_HELP,
    icon: <SwapHorizIcon />,
    id: EToolId.XRAY_VISUALS_CONVERTER,
    label: "X-Ray visuals converter",
    path: "/xray-visuals-converter",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.PLANNED,
  },
  {
    load: () => import("./runtime"),
  }
);
