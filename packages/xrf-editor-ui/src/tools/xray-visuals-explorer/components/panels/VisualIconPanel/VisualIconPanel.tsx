import { comparer } from "@wirestate/mobx";
import { useInjection } from "@wirestate/react";
import { RENDERED_ITEM_ICON_DIRECTORY } from "@xrf/ipc/types/xrf-item";
import { ICopiedText, useCopiedText } from "@xrf/react/copied-text";
import { THoldHandlers, useHold } from "@xrf/react/hold";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorPanelEmpty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverChoiceRow, EditorPopoverSwitchRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { CompareIcon } from "@xrf/ui/icons/compare";
import { ContentCopyIcon } from "@xrf/ui/icons/content-copy";
import { RestartAltIcon } from "@xrf/ui/icons/restart-alt";
import { SaveAltIcon } from "@xrf/ui/icons/save-alt";
import { ReactElement, useCallback } from "react";

import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { IVisualIconSettings } from "@/tools/xray-visuals-explorer/lib/icon/visual-icon-settings";
import { VisualIconService } from "@/tools/xray-visuals-explorer/services/visual-icon";
import { VisualItemsService } from "@/tools/xray-visuals-explorer/services/visual-items";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";

import { VisualIconControls } from "./VisualIconControls";
import { VisualIconPicture } from "./VisualIconPicture";

const BACKDROP_OPTIONS: ReadonlyArray<IChoiceFormRowOption<EPictureBackdrop>> = [
  { label: "Dark", value: EPictureBackdrop.DARK },
  { label: "Grey", value: EPictureBackdrop.GREY },
  { label: "Light", value: EPictureBackdrop.LIGHT },
  { label: "Grid", value: EPictureBackdrop.CHECKERBOARD },
];

/**
 * Panel that makes the open model's inventory icon: it shows the icon in the viewport, edits it and saves it.
 *
 * The picture stays visible above the settings.
 */
export function VisualIconPanel({
  "data-testid": dataTestId = "visual-icon-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const visualsService: VisualsService = useInjection(VisualsService);
  const iconService: VisualIconService = useInjection(VisualIconService);
  const itemsService: VisualItemsService = useInjection(VisualItemsService);

  const { isShown, settings } = iconService;
  const section: Nullable<string> = itemsService.item?.section ?? null;

  const defaults: IVisualIconSettings = itemsService.iconDefaults;

  const onReset = useCallback(() => iconService.setSettings(defaults), [defaults, iconService]);

  const onCopyFailed = useCallback(
    (error: unknown) => iconService.log.warn("Could not copy the icon's section:", error),
    [iconService]
  );
  const copied: ICopiedText = useCopiedText(onCopyFailed);
  const compareHold: THoldHandlers = useHold(iconService.setCompared);

  if (!visualsService.model) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Icon"}>
        <EditorPanelEmpty label={"No visual open. Open one to make its inventory icon."} />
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
        <EditorIconAction
          label={"Reset icon"}
          description={"Back to the default turn, light and size"}
          icon={<RestartAltIcon />}
          isDisabled={comparer.structural(settings, defaults)}
          onClick={onReset}
        />
      }
    >
      <div className={"flex h-full min-h-0 flex-col"}>
        <EditorPanelSection
          className={"shrink-0 border-b border-divider surface-frame"}
          title={"Picture"}
          caption={isShown ? "Drag over the model to turn it, or with Shift to move the key light" : undefined}
          actions={
            <>
              <EditorIconAction
                {...compareHold}
                label={"Hold to compare"}
                description={
                  iconService.canCompare
                    ? "Hold to see the icon without its reflections and sharpness"
                    : "Turn reflections or sharpness up to compare the icon with and without them"
                }
                icon={<CompareIcon />}
                isActive={iconService.isCompared}
                isDisabled={!iconService.canCompare}
              />

              <EditorIconAction
                label={"Copy as config section"}
                description={
                  copied.isCopied
                    ? "Copied"
                    : "Copy how the icon is drawn as a config section; an item naming it in inv_icon_render is drawn so"
                }
                icon={<ContentCopyIcon />}
                onClick={() => copied.copy(itemsService.writeSection())}
              />

              <EditorIconAction
                label={"Save icon"}
                description={
                  section
                    ? `Save the icon as a texture: ${RENDERED_ITEM_ICON_DIRECTORY}\\${section} gives it to the item`
                    : "Save the icon as a PNG or a texture"
                }
                icon={<SaveAltIcon />}
                isDisabled={!iconService.canSave}
                onClick={itemsService.saveIcon}
              />
            </>
          }
        >
          <EditorPopoverSwitchRow
            label={"Icon view"}
            description={"Show the model in the viewport as its icon is drawn"}
            isChecked={isShown}
            onChange={iconService.setShown}
          />

          {isShown ? (
            <>
              <EditorPopoverChoiceRow
                label={"Background"}
                description={"What the model and its picture are shown on; the saved icon is transparent"}
                options={BACKDROP_OPTIONS}
                value={iconService.backdrop}
                onChange={iconService.setBackdrop}
              />

              <VisualIconPicture className={"mt-2"} />
            </>
          ) : null}
        </EditorPanelSection>

        {isShown ? (
          <VisualIconControls
            className={"min-h-0 grow overflow-y-auto"}
            settings={settings}
            defaults={defaults}
            onChange={iconService.setSettings}
          />
        ) : null}
      </div>
    </EditorPanel>
  );
}
