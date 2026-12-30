import { GradientIcon } from "@xrf/ui/icons/gradient";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_SHADERS_EXPLORER_HELP } from "./help";

export const XRAY_SHADERS_EXPLORER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Inspect render shaders and level-compiler shader definitions",
    group: EToolGroupId.SHADERS,
    help: XRAY_SHADERS_EXPLORER_HELP,
    icon: <GradientIcon />,
    id: EToolId.XRAY_SHADERS_EXPLORER,
    label: "X-Ray shaders explorer",
    path: "/xray-shaders-explorer",
    status: EToolStatus.PLANNED,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
