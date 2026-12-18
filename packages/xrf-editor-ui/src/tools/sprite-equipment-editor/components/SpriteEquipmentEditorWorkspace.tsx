import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { EditorToolbarLocation, IEditorLocation } from "@xrf/ui/editor/toolbar";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { RefreshIcon } from "@xrf/ui/icons/refresh";
import { SaveIcon } from "@xrf/ui/icons/save";
import { SaveAltIcon } from "@xrf/ui/icons/save-alt";
import { Typography } from "@xrf/ui/typography";
import { format } from "date-fns";
import { ReactElement, useCallback } from "react";

import { toAssetLocation } from "@/core/assets/lib/asset-location";
import { KeybindCommandsService } from "@/core/commands";
import { WrittenDocument } from "@/core/editing";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { useShellMenus, useShellPanels, useShellStatus } from "@/core/shell/contributions";
import { useToolBusy, useToolDocument } from "@/core/shell/lifecycle";
import { EMenuEntryKind, IMenuContribution } from "@/core/shell/menu/lib";
import {
  COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
  PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
  RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND,
  SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND,
  SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND,
} from "@/tools/sprite-equipment-editor/commands";
import { SPRITE_EQUIPMENT_EDITOR_PANELS } from "@/tools/sprite-equipment-editor/components/panels/sprite-equipment-editor-panels";
import { SPRITE_EQUIPMENT_EDITOR_MENU } from "@/tools/sprite-equipment-editor/menus";
import { IEquipmentSource } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentSaveService } from "@/tools/sprite-equipment-editor/services/equipment-save";
import {
  IOpenEquipmentSprite,
  SpriteEquipmentEditorService,
} from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentGridOptions } from "./editor/EquipmentGridOptions";
import { EquipmentOccupancyToggle } from "./editor/EquipmentOccupancyToggle";
import { EquipmentRepackAction } from "./editor/EquipmentRepackAction";
import { EquipmentSaveConfirmation } from "./editor/EquipmentSaveConfirmation";
import { EquipmentSpriteViewer } from "./sprite-view/EquipmentSpriteViewer";

export function SpriteEquipmentEditorWorkspace({
  "data-testid": dataTestId = "sprite-equipment-editor-workspace",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const spriteEquipmentService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const gridService: EquipmentGridService = useInjection(EquipmentGridService);
  const saveService: EquipmentSaveService = useInjection(EquipmentSaveService);
  const commandsService: KeybindCommandsService = useInjection(KeybindCommandsService);
  const spriteImage: Nullable<IOpenEquipmentSprite> = spriteEquipmentService.spriteImage.value;
  const location: Nullable<IEditorLocation> = spriteImage
    ? (toAssetLocation(spriteImage.metadata.location.asset) ??
      (spriteImage.metadata.location.path ? { path: spriteImage.metadata.location.path } : null))
    : null;

  const isLoading: boolean = spriteEquipmentService.spriteImage.isLoading;
  const repackedAt: Nullable<number> = spriteEquipmentService.repackedAt;
  const error: Nullable<Error> = spriteEquipmentService.spriteImage.error;
  const outsideCount: number = gridService.layout?.outside.length ?? 0;
  const document: WrittenDocument<IEquipmentSource> = saveService.published;

  const onReload = useCallback(() => void spriteEquipmentService.refresh(), [spriteEquipmentService]);

  const onSave = useCallback(() => commandsService.execute(SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND), [commandsService]);

  const onSaveAs = useCallback(
    () => commandsService.execute(SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND),
    [commandsService]
  );

  // Closing does not navigate: the tool shows its own picker again once nothing is open.
  const onClose = useCallback(() => spriteEquipmentService.close(), [spriteEquipmentService]);

  useShellPanels(() => SPRITE_EQUIPMENT_EDITOR_PANELS, []);

  useShellMenus(
    (): Array<IMenuContribution> => [
      {
        section: SPRITE_EQUIPMENT_EDITOR_MENU.sections.sprite,
        entries: [
          { kind: EMenuEntryKind.COMMAND, command: SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND },
          { kind: EMenuEntryKind.COMMAND, command: SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND },
          { kind: EMenuEntryKind.COMMAND, command: RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND },
        ],
      },
      {
        section: SPRITE_EQUIPMENT_EDITOR_MENU.sections.picture,
        entries: [
          { kind: EMenuEntryKind.COMMAND, command: COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND },
          { kind: EMenuEntryKind.COMMAND, command: PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND },
        ],
      },
    ],
    []
  );

  useShellStatus(
    spriteImage
      ? [
          // As the grid is sized here, which a save writes.
          `${gridService.sheetPixels?.width ?? spriteImage.image.width} x ${gridService.sheetPixels?.height ?? spriteImage.image.height}`,
          `${spriteImage.metadata.sprites.length} sprites`,
          // Only when there are any: a sheet whose configuration fits inside it should not carry a zero.
          ...(outsideCount ? [`${outsideCount} outside`] : []),
          // Where the sheet came from, said only when it is the case worth knowing about.
          ...(spriteImage.metadata.location.path ? [] : ["archived"]),
          ...(repackedAt ? [`Repacked ${format(repackedAt, "HH:mm")}`] : []),
        ]
      : []
  );

  useToolBusy(isLoading);

  useToolDocument(document);

  return (
    <EditorLayout
      data-testid={dataTestId}
      id={id}
      className={className}
      toolbar={
        <EditorToolbar
          subtitle={location ? <EditorToolbarLocation location={location} /> : undefined}
          actions={
            <>
              <EquipmentOccupancyToggle />

              <EquipmentGridOptions />

              <EquipmentRepackAction />

              <EditorIconAction
                label={SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND.label}
                description={
                  document.unsavedCount
                    ? `Write ${document.unsavedCount} change(s) into the configs, and the sheet where it changes`
                    : "Nothing to save"
                }
                icon={<SaveIcon />}
                isDisabled={!document.canSave}
                onClick={onSave}
              />

              <EditorIconAction
                label={SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND.label}
                description={SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND.description}
                icon={<SaveAltIcon />}
                isDisabled={!saveService.canSaveAs}
                onClick={onSaveAs}
              />

              <EditorIconAction
                label={"Reload sprite"}
                description={"Reload sprite (F5)"}
                icon={<RefreshIcon />}
                isDisabled={isLoading}
                onClick={onReload}
              />
            </>
          }
          onBack={onClose}
        />
      }
      banner={
        error ? (
          <Alert severity={"error"} variant={"outlined"} onClose={spriteEquipmentService.clearSpriteError}>
            <Typography className={"wrap-anywhere"} variant={"caption"}>
              {String(error)}
            </Typography>
          </Alert>
        ) : null
      }
    >
      <div className={"workspace flex max-h-full max-w-full grow items-center justify-center"}>
        <EquipmentSpriteViewer />
      </div>

      <EquipmentSaveConfirmation />
    </EditorLayout>
  );
}
