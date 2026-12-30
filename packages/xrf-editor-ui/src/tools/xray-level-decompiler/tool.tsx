import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_LEVEL_DECOMPILER_HELP } from "./help";

export const XRAY_LEVEL_DECOMPILER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Reconstruct editable scenes from compiled game levels",
    group: EToolGroupId.LEVEL,
    help: XRAY_LEVEL_DECOMPILER_HELP,
    icon: <AccountTreeIcon />,
    id: EToolId.XRAY_LEVEL_DECOMPILER,
    label: "X-Ray level decompiler",
    path: "/xray-level-decompiler",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
