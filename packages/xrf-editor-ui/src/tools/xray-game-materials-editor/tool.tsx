import { LayersIcon } from "@xrf/ui/icons/layers";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_GAME_MATERIALS_EDITOR_HELP } from "./help";

export const XRAY_GAME_MATERIALS_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Edit physical materials and their interaction pairs",
    group: EToolGroupId.MATERIALS,
    help: XRAY_GAME_MATERIALS_EDITOR_HELP,
    icon: <LayersIcon />,
    id: EToolId.XRAY_GAME_MATERIALS_EDITOR,
    label: "X-Ray game materials editor",
    path: "/xray-game-materials-editor",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.PLANNED,
  },
  {
    load: () => import("./runtime"),
  }
);
