import { CompareArrowsIcon } from "@xrf/ui/icons/compare-arrows";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_GAMEDATA_COMPARER_HELP } from "./help";

export const XRAY_GAMEDATA_COMPARER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Compare installations, mods and effective asset contents",
    group: EToolGroupId.GAMEDATA,
    help: XRAY_GAMEDATA_COMPARER_HELP,
    icon: <CompareArrowsIcon />,
    id: EToolId.XRAY_GAMEDATA_COMPARER,
    label: "X-Ray gamedata comparer",
    path: "/xray-gamedata-comparer",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.PLANNED,
  },
  {
    load: () => import("./runtime"),
  }
);
