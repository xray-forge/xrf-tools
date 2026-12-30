import { BuildIcon } from "@xrf/ui/icons/build";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_LEVEL_COMPILER_HELP } from "./help";

export const XRAY_LEVEL_COMPILER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Compile editable level scenes into game-ready locations",
    group: EToolGroupId.LEVEL,
    help: XRAY_LEVEL_COMPILER_HELP,
    icon: <BuildIcon />,
    id: EToolId.XRAY_LEVEL_COMPILER,
    label: "X-Ray level compiler",
    path: "/xray-level-compiler",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
