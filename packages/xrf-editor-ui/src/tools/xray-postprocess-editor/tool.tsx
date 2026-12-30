import { FilterIcon } from "@xrf/ui/icons/filter";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_POSTPROCESS_EDITOR_HELP } from "./help";

export const XRAY_POSTPROCESS_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Author postprocess effect curves and previews",
    group: EToolGroupId.ENVIRONMENT,
    help: XRAY_POSTPROCESS_EDITOR_HELP,
    icon: <FilterIcon />,
    id: EToolId.XRAY_POSTPROCESS_EDITOR,
    label: "X-Ray postprocess editor",
    path: "/xray-postprocess-editor",
    platform: EToolPlatform.XRAY,
    status: EToolStatus.PLANNED,
  },
  {
    load: () => import("./runtime"),
  }
);
