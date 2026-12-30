import { ReactElement } from "react";

import { PlannedTool } from "@/core/shell/chrome/PlannedTool";

export function XrayShadersEditorTool(): ReactElement {
  return <PlannedTool description={"Edit render and level-compiler shader libraries."} />;
}
