import { SurroundSoundIcon } from "@xrf/ui/icons/surround-sound";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_SOUND_ENVIRONMENTS_EDITOR_HELP } from "./help";

export const XRAY_SOUND_ENVIRONMENTS_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Edit acoustic environments and reverb presets",
    group: EToolGroupId.SOUNDS,
    help: XRAY_SOUND_ENVIRONMENTS_EDITOR_HELP,
    icon: <SurroundSoundIcon />,
    id: EToolId.XRAY_SOUND_ENVIRONMENTS_EDITOR,
    label: "X-Ray sound environments editor",
    path: "/xray-sound-environments-editor",
    status: EToolStatus.PLANNED,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
