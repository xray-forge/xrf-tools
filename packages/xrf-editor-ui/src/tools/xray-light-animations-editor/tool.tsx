import { LightbulbIcon } from "@xrf/ui/icons/lightbulb";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_LIGHT_ANIMATIONS_EDITOR_HELP } from "./help";

export const XRAY_LIGHT_ANIMATIONS_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Edit animated light colors and timing",
    group: EToolGroupId.ENVIRONMENT,
    help: XRAY_LIGHT_ANIMATIONS_EDITOR_HELP,
    icon: <LightbulbIcon />,
    id: EToolId.XRAY_LIGHT_ANIMATIONS_EDITOR,
    label: "X-Ray light animations editor",
    path: "/xray-light-animations-editor",
    status: EToolStatus.PLANNED,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
