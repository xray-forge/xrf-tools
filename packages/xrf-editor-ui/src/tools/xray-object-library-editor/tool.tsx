import { CollectionsBookmarkIcon } from "@xrf/ui/icons/collections-bookmark";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";

import { XRAY_OBJECT_LIBRARY_EDITOR_HELP } from "./help";

export const XRAY_OBJECT_LIBRARY_EDITOR_TOOL: IToolDescriptor = createToolDescriptor(
  {
    description: "Manage reusable source objects and their previews",
    group: EToolGroupId.VISUALS,
    help: XRAY_OBJECT_LIBRARY_EDITOR_HELP,
    icon: <CollectionsBookmarkIcon />,
    id: EToolId.XRAY_OBJECT_LIBRARY_EDITOR,
    label: "X-Ray object library editor",
    path: "/xray-object-library-editor",
    status: EToolStatus.PLANNED,
    tag: EToolTag.XRAY,
  },
  {
    load: () => import("./runtime"),
  }
);
