import { AutoAwesomeIcon } from "@xrf/ui/icons/auto-awesome";
import { FormatListBulletedIcon as ListIcon } from "@xrf/ui/icons/format-list-bulleted";
import { Inventory2Icon } from "@xrf/ui/icons/inventory2";
import { WarningAmberIcon as WarningIcon } from "@xrf/ui/icons/warning-amber";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { EquipmentDraftPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentDraftPanel";
import { EquipmentFindingsPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentFindingsPanel";
import { EquipmentIconPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentIconPanel";
import { EquipmentSpritesPanel } from "@/tools/sprite-equipment-editor/components/panels/EquipmentSpritesPanel";
import { EEquipmentPanelId } from "@/tools/sprite-equipment-editor/lib/panels/equipment-panel-id";

/**
 * Side panels of the equipment sprite editor.
 */
export const SPRITE_EQUIPMENT_EDITOR_PANELS: Array<IShellPanel> = [
  {
    icon: <ListIcon />,
    id: EEquipmentPanelId.SPRITES,
    isOpenByDefault: true,
    label: "Sprites",
    side: "left",
    render: () => <EquipmentSpritesPanel />,
  },
  {
    icon: <Inventory2Icon />,
    id: EEquipmentPanelId.ICON,
    label: "Icon",
    render: () => <EquipmentIconPanel />,
  },
  {
    icon: <AutoAwesomeIcon />,
    id: EEquipmentPanelId.DRAFT,
    label: "New sheet",
    render: () => <EquipmentDraftPanel />,
  },
  {
    icon: <WarningIcon />,
    id: EEquipmentPanelId.PROBLEMS,
    label: "Problems",
    render: () => <EquipmentFindingsPanel />,
  },
];
