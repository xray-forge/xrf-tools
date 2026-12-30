import { BlurOnIcon } from "@xrf/ui/icons/blur-on";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_PARTICLES_EXPLORER_HELP } from "./help";

export const XRAY_PARTICLES_EXPLORER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Browse particle effects, groups and dependencies",
    group: EToolGroupId.PARTICLES,
    help: XRAY_PARTICLES_EXPLORER_HELP,
    icon: <BlurOnIcon />,
    id: EToolId.XRAY_PARTICLES_EXPLORER,
    label: "X-Ray particles explorer",
    path: "/xray-particles-explorer",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.PLANNED,
  },
  {
    load: () => import("./runtime"),
  }
);
