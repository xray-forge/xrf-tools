import { AutoAwesomeIcon } from "@xrf/ui/icons/auto-awesome";
import { FormatListBulletedIcon as ListIcon } from "@xrf/ui/icons/format-list-bulleted";
import { WarningAmberIcon as WarningIcon } from "@xrf/ui/icons/warning-amber";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { EquipmentDraftPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentDraftPanel";
import { EquipmentFindingsPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentFindingsPanel";
import { EquipmentSpritesPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentSpritesPanel";

/** The panels the sprite editor offers. */
export const SPRITE_EQUIPMENT_EDITOR_PANELS: Array<IShellPanel> = [
  {
    icon: <ListIcon />,
    id: "sprites",
    isOpenByDefault: true,
    label: "Sprites",
    render: () => <EquipmentSpritesPanel />,
  },
  {
    icon: <AutoAwesomeIcon />,
    id: "new-sheet",
    label: "New sheet",
    render: () => <EquipmentDraftPanel />,
  },
  {
    icon: <WarningIcon />,
    id: "problems",
    label: "Problems",
    render: () => <EquipmentFindingsPanel />,
  },
];
