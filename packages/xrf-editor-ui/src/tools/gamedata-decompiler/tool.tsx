import { ImportExportIcon } from "@xrf/ui/icons/import-export";

import { EToolGroupId, EToolId, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { GAMEDATA_DECOMPILER_HELP } from "./help";

export const GAMEDATA_DECOMPILER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Turn a whole gamedata into the rawdata it is built from",
    group: EToolGroupId.GAMEDATA,
    help: GAMEDATA_DECOMPILER_HELP,
    icon: <ImportExportIcon />,
    id: EToolId.GAMEDATA_DECOMPILER,
    label: "Gamedata decompiler",
    path: "/gamedata-decompiler",
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
