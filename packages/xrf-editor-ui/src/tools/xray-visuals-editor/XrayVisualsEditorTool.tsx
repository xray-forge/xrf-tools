import { ReactElement } from "react";

import { PlannedTool } from "@/core/shell/chrome/PlannedTool";

export function XrayVisualsEditorTool(): ReactElement {
  return <PlannedTool description={"Edit model surfaces, skeletons and motion properties."} />;
}
