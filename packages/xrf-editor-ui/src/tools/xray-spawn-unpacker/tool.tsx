import { UnarchiveIcon } from "@xrf/ui/icons/unarchive";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_SPAWN_UNPACKER_HELP } from "./help";

export const XRAY_SPAWN_UNPACKER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Extract a spawn file into editable chunks",
    group: EToolGroupId.SPAWNS,
    icon: <UnarchiveIcon />,
    help: XRAY_SPAWN_UNPACKER_HELP,
    id: EToolId.XRAY_SPAWN_UNPACKER,
    label: "X-Ray spawn unpacker",
    path: "/xray-spawn-unpacker",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
