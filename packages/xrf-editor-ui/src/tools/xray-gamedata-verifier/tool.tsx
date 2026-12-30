import { FactCheckIcon } from "@xrf/ui/icons/fact-check";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_GAMEDATA_VERIFIER_HELP } from "./help";

export const XRAY_GAMEDATA_VERIFIER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Run every check over a gamedata tree",
    group: EToolGroupId.GAMEDATA,
    help: XRAY_GAMEDATA_VERIFIER_HELP,
    icon: <FactCheckIcon />,
    id: EToolId.XRAY_GAMEDATA_VERIFIER,
    label: "X-Ray gamedata verifier",
    path: "/xray-gamedata-verifier",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
