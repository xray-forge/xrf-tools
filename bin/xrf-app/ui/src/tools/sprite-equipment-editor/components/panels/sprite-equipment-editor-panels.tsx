import { FormatListBulletedIcon as ListIcon } from "@xrf/ui/icons/format-list-bulleted";
import { WarningAmberIcon as WarningIcon } from "@xrf/ui/icons/warning-amber";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { EquipmentFindingsPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentFindingsPanel";
import { EquipmentOccupantsPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentOccupantsPanel";

/** The panels the sprite editor offers. */
export const SPRITE_EQUIPMENT_EDITOR_PANELS: Array<IShellPanel> = [
  {
    icon: <ListIcon />,
    id: "occupants",
    isOpenByDefault: true,
    label: "Occupants",
    render: () => <EquipmentOccupantsPanel />,
  },
  {
    icon: <WarningIcon />,
    id: "problems",
    label: "Problems",
    render: () => <EquipmentFindingsPanel />,
  },
];
