import { AnimationIcon } from "@xrf/ui/icons/animation";
import { DataObjectIcon } from "@xrf/ui/icons/data-object";
import { Inventory2Icon } from "@xrf/ui/icons/inventory2";
import { ViewListIcon } from "@xrf/ui/icons/view-list";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { VISUAL_PANELS } from "@/core/visuals/components/panels/visual-panels";
import { VisualItemsMenu } from "@/tools/xray-visuals-explorer/components/items";
import { VisualIconPanel } from "@/tools/xray-visuals-explorer/components/panels/VisualIconPanel";
import { VisualMotionsPanel } from "@/tools/xray-visuals-explorer/components/panels/VisualMotionsPanel";
import { VisualObjectSourcePanel } from "@/tools/xray-visuals-explorer/components/panels/VisualObjectSourcePanel";

/**
 * Panel that lists and plays the motions.
 *
 * It is not among the shared inspection panels, because it needs `VisualMotionService`, which only this tool binds.
 */
const MOTIONS_PANEL: IShellPanel = {
  icon: <AnimationIcon />,
  id: "motions",
  label: "Motions",
  render: () => <VisualMotionsPanel />,
};

/**
 * Panel that makes the model's inventory icon, shown live in the viewport.
 */
const ICON_PANEL: IShellPanel = {
  icon: <Inventory2Icon />,
  id: "icon",
  label: "Icon",
  render: () => <VisualIconPanel />,
};

/**
 * Panel of the items the browsed configs declare.
 */
const ITEMS_PANEL: IShellPanel = {
  icon: <ViewListIcon />,
  id: "items",
  label: "Items",
  render: () => <VisualItemsMenu />,
  side: "left",
};

/**
 * Panel of an SDK object's source data. Only this tool opens SDK objects.
 */
const SOURCE_PANEL: IShellPanel = {
  icon: <DataObjectIcon />,
  id: "source",
  label: "Source",
  render: () => <VisualObjectSourcePanel />,
};

/**
 * Panels of the explorer, in stripe order. The motions follow the bones, and the icon and the source come last.
 */
export const VISUALS_EXPLORER_PANELS: Array<IShellPanel> = [
  ITEMS_PANEL,
  ...VISUAL_PANELS.flatMap((panel: IShellPanel) => (panel.id === "bones" ? [panel, MOTIONS_PANEL] : [panel])),
  ICON_PANEL,
  SOURCE_PANEL,
];
