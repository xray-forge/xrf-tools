import { ImportExportIcon } from "@xrf/ui/icons/import-export";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_GAMEDATA_DECOMPILER_HELP } from "./help";

export const XRAY_GAMEDATA_DECOMPILER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Turn a whole gamedata into the rawdata it is built from",
    group: EToolGroupId.GAMEDATA,
    help: XRAY_GAMEDATA_DECOMPILER_HELP,
    icon: <ImportExportIcon />,
    id: EToolId.XRAY_GAMEDATA_DECOMPILER,
    label: "X-Ray gamedata decompiler",
    path: "/xray-gamedata-decompiler",
    status: EToolStatus.READY,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
