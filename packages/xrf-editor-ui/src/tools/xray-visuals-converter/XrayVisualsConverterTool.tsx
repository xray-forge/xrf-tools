import { ReactElement } from "react";

import { PlannedTool } from "@/core/shell/chrome/PlannedTool";

export function XrayVisualsConverterTool(): ReactElement {
  return <PlannedTool description={"Convert models and animations between game and editable formats."} />;
}
