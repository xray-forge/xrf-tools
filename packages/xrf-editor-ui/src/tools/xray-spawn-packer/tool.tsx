import { Inventory2Icon } from "@xrf/ui/icons/inventory2";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_SPAWN_PACKER_HELP } from "./help";

export const XRAY_SPAWN_PACKER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Build a spawn file from unpacked chunks",
    group: EToolGroupId.SPAWNS,
    icon: <Inventory2Icon />,
    help: XRAY_SPAWN_PACKER_HELP,
    id: EToolId.XRAY_SPAWN_PACKER,
    label: "X-Ray spawn packer",
    path: "/xray-spawn-packer",
    status: EToolStatus.READY,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
