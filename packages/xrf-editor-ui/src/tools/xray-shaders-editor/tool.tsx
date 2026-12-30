import { PaletteIcon } from "@xrf/ui/icons/palette";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_SHADERS_EDITOR_HELP } from "./help";

export const XRAY_SHADERS_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Edit render and level-compiler shader libraries",
    group: EToolGroupId.SHADERS,
    help: XRAY_SHADERS_EDITOR_HELP,
    icon: <PaletteIcon />,
    id: EToolId.XRAY_SHADERS_EDITOR,
    label: "X-Ray shaders editor",
    path: "/xray-shaders-editor",
    status: EToolStatus.PLANNED,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
