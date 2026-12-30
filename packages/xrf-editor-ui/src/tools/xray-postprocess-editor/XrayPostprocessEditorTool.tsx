import { ReactElement } from "react";

import { PlannedTool } from "@/core/shell/chrome/PlannedTool";

export function XrayPostprocessEditorTool(): ReactElement {
  return <PlannedTool description={"Author postprocess effect curves and previews."} />;
}
