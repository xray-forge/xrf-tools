import { ViewInArIcon } from "@xrf/ui/icons/view-in-ar";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_VISUALS_EXPLORER_HELP } from "./help";

export const XRAY_VISUALS_EXPLORER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Browse and preview game visuals in 3D",
    group: EToolGroupId.VISUALS,
    help: XRAY_VISUALS_EXPLORER_HELP,
    icon: <ViewInArIcon />,
    id: EToolId.XRAY_VISUALS_EXPLORER,
    label: "X-Ray visuals explorer",
    path: "/xray-visuals-explorer",
    status: EToolStatus.READY,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
