import { ReactElement } from "react";

import { PlannedTool } from "@/core/shell/chrome/PlannedTool";

export function XrayObjectLibraryEditorTool(): ReactElement {
  return <PlannedTool description={"Manage reusable source objects and their previews."} />;
}
