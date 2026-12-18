import { AssetService } from "@/core/assets/services";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { EquipmentClipboardService } from "@/tools/sprite-equipment-editor/services/equipment-clipboard";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";
import { EquipmentPictureService } from "@/tools/sprite-equipment-editor/services/equipment-picture";
import { EquipmentSaveService } from "@/tools/sprite-equipment-editor/services/equipment-save";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { EquipmentSlotService } from "@/tools/sprite-equipment-editor/services/equipment-slot";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

export { SpriteEquipmentEditorTool as Component } from "./SpriteEquipmentEditorTool";

export const container: IContainerDefinition = {
  bindings: [
    AssetService,
    SpriteEquipmentPackerService,
    SpriteEquipmentEditorService,
    EquipmentGridService,
    EquipmentDocumentService,
    EquipmentDraftService,
    EquipmentSaveService,
    EquipmentSheetViewService,
    EquipmentIconService,
    EquipmentSlotService,
    EquipmentPictureService,
    EquipmentClipboardService,
  ],
};
