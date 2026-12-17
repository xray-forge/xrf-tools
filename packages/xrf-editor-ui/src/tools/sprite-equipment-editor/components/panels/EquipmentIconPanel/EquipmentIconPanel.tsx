import { comparer } from "@wirestate/mobx";
import { useInjection } from "@wirestate/react";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorPanelEmpty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverSelectRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { RestartAltIcon } from "@xrf/ui/icons/restart-alt";
import { SaveIcon } from "@xrf/ui/icons/save";
import { UndoIcon } from "@xrf/ui/icons/undo";
import { MenuItem } from "@xrf/ui/menu";
import { ReactElement, useCallback, useEffect } from "react";

import { IconLookControls } from "@/core/icons/components/IconLookControls";
import { IconSettingsReference } from "@/core/icons/components/IconSettingsReference";
import { IconViewControls } from "@/core/icons/components/IconViewControls";
import { IIconSettings, TIconLook } from "@/core/icons/lib/icon-settings";
import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentIconPictures } from "./EquipmentIconPictures";

/**
 * Changes how the picked item's icon is drawn from its model, shows it at once, and saves it into the item's configs.
 * The pictures stay in sight over the settings they are drawn by.
 */
export function EquipmentIconPanel({
  "data-testid": dataTestId = "equipment-icon-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const editorService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const gridService: EquipmentGridService = useInjection(EquipmentGridService);
  const draftService: EquipmentDraftService = useInjection(EquipmentDraftService);
  const iconService: EquipmentIconService = useInjection(EquipmentIconService);

  const { defaults, hasModel, isChanged, item, sprite } = iconService;
  const settings: Nullable<IIconSettings> = hasModel ? iconService.settings : null;
  const { error } = iconService.reading;
  const isBusy: boolean = iconService.saving.isLoading || draftService.isBusy;

  const onLookChange = useCallback((look: TIconLook) => iconService.change({ look }), [iconService]);

  useEffect(() => {
    iconService.setShown(true);

    return () => iconService.setShown(false);
  }, [iconService]);

  if (!editorService.sprite.value?.canCompose || !sprite) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Icon"}>
        <EditorPanelEmpty
          label={
            editorService.sprite.value?.canCompose
              ? "Pick an item in the list or on the sheet to change how its icon is drawn."
              : "Only items of a game folder are drawn from models. Open its inventory sheet with the folder's configs."
          }
        />
      </EditorPanel>
    );
  }

  return (
    <EditorPanel
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Icon"}
      actions={
        <>
          <EditorIconAction
            label={"Reset icon"}
            description={"Draw it as any item of its kind is drawn"}
            icon={<RestartAltIcon />}
            isDisabled={!settings || comparer.structural(settings, defaults)}
            onClick={iconService.reset}
          />

          <EditorIconAction
            label={"Undo changes"}
            description={"Back to how its configs draw it"}
            icon={<UndoIcon />}
            isDisabled={!isChanged}
            onClick={iconService.revert}
          />

          <EditorIconAction
            label={"Save to configs"}
            description={"Write how it is drawn into the item's configs, which the game and the next sheets read"}
            icon={<SaveIcon />}
            isDisabled={!isChanged || isBusy}
            onClick={() => void iconService.save()}
          />
        </>
      }
    >
      <div className={"flex h-full min-h-0 flex-col"}>
        <EditorPanelSection
          className={"shrink-0 border-b border-divider surface-frame"}
          title={sprite.section}
          caption={
            isChanged
              ? "Changed and not saved yet"
              : "Drag the drawn icon to turn it, or with Shift to move the key light"
          }
        >
          {gridService.selectedSprites.length > 1 ? (
            <EditorPopoverSelectRow
              label={"Item"}
              description={"Which of the items sharing this slot to change"}
              value={sprite.section}
              onChange={iconService.select}
            >
              {gridService.selectedSprites.map((it: EquipmentSprite) => (
                <MenuItem key={it.section} value={it.section}>
                  {it.section}
                </MenuItem>
              ))}
            </EditorPopoverSelectRow>
          ) : null}

          <EquipmentIconPictures className={"mt-2"} />

          {error ? (
            <Alert className={"mt-2 wrap-anywhere"} severity={"error"}>
              {error.message}
            </Alert>
          ) : null}
        </EditorPanelSection>

        {settings ? (
          <IconSettingsReference defaults={defaults}>
            <div className={"min-h-0 grow overflow-y-auto"}>
              <IconViewControls settings={settings} onChange={iconService.change} />

              <IconLookControls look={settings.look} defaults={defaults.look} onChange={onLookChange} />
            </div>
          </IconSettingsReference>
        ) : null}

        {item && !hasModel ? <EditorPanelEmpty label={"The item names no model to be drawn from."} /> : null}
      </div>
    </EditorPanel>
  );
}
