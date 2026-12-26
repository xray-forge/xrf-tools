import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";
import { InfoIcon } from "@xrf/ui/icons/info";
import { LayersIcon } from "@xrf/ui/icons/layers";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { VisualBonesPanel } from "@/core/visuals/components/panels/VisualBonesPanel";
import { VisualHeaderPanel } from "@/core/visuals/components/panels/VisualHeaderPanel";
import { VisualMaterialsPanel } from "@/core/visuals/components/panels/VisualMaterialsPanel";

/**
 * Inspection panels for any tool that shows a visual.
 *
 * Motions are not included, because playing them needs a service that each tool binds itself.
 */
export const VISUAL_PANELS: Array<IShellPanel> = [
  { id: "header", label: "Header", icon: <InfoIcon />, render: () => <VisualHeaderPanel /> },
  { id: "bones", label: "Bones", icon: <AccountTreeIcon />, render: () => <VisualBonesPanel /> },
  { id: "materials", label: "Materials", icon: <LayersIcon />, render: () => <VisualMaterialsPanel /> },
];
