import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_SPAWN_COMPILER_HELP } from "./help";

export const XRAY_SPAWN_COMPILER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Build a game's game spawn from its built levels",
    group: EToolGroupId.SPAWNS,
    help: XRAY_SPAWN_COMPILER_HELP,
    icon: <AccountTreeIcon />,
    id: EToolId.XRAY_SPAWN_COMPILER,
    label: "X-Ray spawn compiler",
    path: "/xray-spawn-compiler",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
