import { InfoIcon } from "@xrf/ui/icons/info";

import { IShellPanel } from "@/core/shell/panels/shell-panel";

import { SpawnRowDetailsPanel } from "./details/SpawnRowDetailsPanel";

/**
 * Side panels of the spawn editor.
 */
export const SPAWN_EDITOR_PANELS: Array<IShellPanel> = [
  {
    id: "details",
    label: "Row details",
    icon: <InfoIcon />,
    isOpenByDefault: false,
    render: () => <SpawnRowDetailsPanel />,
  },
];
