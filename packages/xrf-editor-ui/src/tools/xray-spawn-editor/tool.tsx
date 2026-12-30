import { MapIcon } from "@xrf/ui/icons/map";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_SPAWN_EDITOR_HELP } from "./help";

export const XRAY_SPAWN_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Browse and edit a packed spawn file",
    group: EToolGroupId.SPAWNS,
    icon: <MapIcon />,
    help: XRAY_SPAWN_EDITOR_HELP,
    id: EToolId.XRAY_SPAWN_EDITOR,
    label: "X-Ray spawn editor",
    path: "/xray-spawn-editor",
    status: EToolStatus.READY,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
