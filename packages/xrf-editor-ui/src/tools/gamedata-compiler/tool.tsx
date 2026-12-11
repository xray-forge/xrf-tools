import { ConstructionIcon } from "@xrf/ui/icons/construction";

import { EToolGroupId, EToolId, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { GAMEDATA_COMPILER_HELP } from "./help";

export const GAMEDATA_COMPILER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Compile a rawdata tree into the gamedata the game loads",
    group: EToolGroupId.GAMEDATA,
    help: GAMEDATA_COMPILER_HELP,
    icon: <ConstructionIcon />,
    id: EToolId.GAMEDATA_COMPILER,
    label: "Gamedata compiler",
    path: "/gamedata-compiler",
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
