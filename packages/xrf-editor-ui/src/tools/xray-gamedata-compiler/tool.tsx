import { ConstructionIcon } from "@xrf/ui/icons/construction";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_GAMEDATA_COMPILER_HELP } from "./help";

export const XRAY_GAMEDATA_COMPILER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Compile a rawdata tree into the gamedata the game loads",
    group: EToolGroupId.GAMEDATA,
    help: XRAY_GAMEDATA_COMPILER_HELP,
    icon: <ConstructionIcon />,
    id: EToolId.XRAY_GAMEDATA_COMPILER,
    label: "X-Ray gamedata compiler",
    path: "/xray-gamedata-compiler",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
