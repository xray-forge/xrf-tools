import { EditLocationAltIcon } from "@xrf/ui/icons/edit-location-alt";

import { FRAME_LEVEL_SELECTION_KEYBIND_COMMAND } from "@/core/level/commands";
import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_LEVEL_EDITOR_HELP } from "./help";

export const XRAY_LEVEL_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "View an SDK level scene and its objects",
    group: EToolGroupId.LEVEL,
    help: XRAY_LEVEL_EDITOR_HELP,
    icon: <EditLocationAltIcon />,
    id: EToolId.XRAY_LEVEL_EDITOR,
    keybindCommands: [FRAME_LEVEL_SELECTION_KEYBIND_COMMAND],
    label: "X-Ray level editor",
    path: "/xray-level-editor",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
