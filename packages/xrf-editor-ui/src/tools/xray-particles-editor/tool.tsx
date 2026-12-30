import { AutoAwesomeIcon } from "@xrf/ui/icons/auto-awesome";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_PARTICLES_EDITOR_HELP } from "./help";

export const XRAY_PARTICLES_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Author particle effects and groups with a live preview",
    group: EToolGroupId.PARTICLES,
    help: XRAY_PARTICLES_EDITOR_HELP,
    icon: <AutoAwesomeIcon />,
    id: EToolId.XRAY_PARTICLES_EDITOR,
    label: "X-Ray particles editor",
    path: "/xray-particles-editor",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.PLANNED,
  },
  {
    load: () => import("./runtime"),
  }
);
