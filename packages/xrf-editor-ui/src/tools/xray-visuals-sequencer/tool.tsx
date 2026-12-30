import { PlaylistPlayIcon } from "@xrf/ui/icons/playlist-play";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_VISUALS_SEQUENCER_HELP } from "./help";

export const XRAY_VISUALS_SEQUENCER_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Compose ordered animation sequences from a visual's motions",
    group: EToolGroupId.VISUALS,
    icon: <PlaylistPlayIcon />,
    help: XRAY_VISUALS_SEQUENCER_HELP,
    id: EToolId.XRAY_VISUALS_SEQUENCER,
    label: "X-Ray visuals sequencer",
    path: "/xray-visuals-sequencer",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.READY,
  },
  {
    load: () => import("./runtime"),
  }
);
