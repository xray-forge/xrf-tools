import { AccessibilityNewIcon } from "@xrf/ui/icons/accessibility-new";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_VISUALS_EDITOR_HELP } from "./help";

export const XRAY_VISUALS_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Edit model surfaces, skeletons and motion properties",
    group: EToolGroupId.VISUALS,
    help: XRAY_VISUALS_EDITOR_HELP,
    icon: <AccessibilityNewIcon />,
    id: EToolId.XRAY_VISUALS_EDITOR,
    label: "X-Ray visuals editor",
    path: "/xray-visuals-editor",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.PLANNED,
  },
  {
    load: () => import("./runtime"),
  }
);
