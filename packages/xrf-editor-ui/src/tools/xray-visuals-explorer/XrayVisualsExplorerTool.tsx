import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { EditorToolbarLocation } from "@xrf/ui/editor/toolbar";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback, useMemo, useState } from "react";

import { IconDragArea } from "@/core/icons/components/IconDragArea";
import { SessionTool } from "@/core/session/components/SessionTool";
import { VisualPreviewLayout } from "@/core/visuals/components/preview/VisualPreviewLayout";
import { IOpenVisual } from "@/core/visuals/services";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { toVisualSessionLocation } from "@/tools/xray-visuals-explorer/lib/visual-location";
import { VisualIconService } from "@/tools/xray-visuals-explorer/services/visual-icon";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";
import { VisualsBrowseService } from "@/tools/xray-visuals-explorer/services/visuals-browse";

import { VISUALS_EXPLORER_PANELS } from "./components/panels";
import { VisualsMenu } from "./components/tree";
import { VisualsExplorerOpenForm } from "./components/VisualsExplorerOpenForm";

/**
 * Tool that browses a tree of visuals or shows a single model.
 *
 * The preview layout stays mounted while a model loads, so moving through the tree keeps the tree and the viewport.
 */
export function XrayVisualsExplorerTool({
  "data-testid": dataTestId = "visuals-explorer-tool",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const visualsService: VisualsService = useInjection(VisualsService);
  const browseService: VisualsBrowseService = useInjection(VisualsBrowseService);
  const loadService: VisualLoadService = useInjection(VisualLoadService);
  const iconService: VisualIconService = useInjection(VisualIconService);

  const [isPickerOpen, setPickerOpen] = useState(false);

  const visual: Nullable<IOpenVisual> = visualsService.visual.value;
  const isBrowsing: boolean = browseService.isBrowsing;

  const source = visualsService.selected?.source ?? null;
  const location = useMemo(
    () => toVisualSessionLocation(browseService.rootsLabel, source, browseService.visuals.value ?? []),
    [browseService.rootsLabel, source, browseService.visuals.value]
  );

  const onBack = useCallback(() => setPickerOpen(true), []);

  const onDeselect = useCallback(() => void visualsService.close(), [visualsService]);

  const onFinished = useCallback(() => setPickerOpen(false), []);

  /**
   * Browses the folder of the open model.
   */
  const onBrowse = useCallback(() => {
    const root: Nullable<string> = visualsService.containingRoot;

    if (root) {
      void browseService.open(root);
    }
  }, [browseService, visualsService.containingRoot]);

  return (
    <SessionTool
      root={loadService.selection}
      isOpen={!isPickerOpen && (visual !== null || isBrowsing)}
      openForm={<VisualsExplorerOpenForm onFinished={onFinished} />}
      workspace={
        <VisualPreviewLayout
          data-testid={dataTestId}
          id={id}
          className={className}
          subtitle={location ? <EditorToolbarLocation location={location} /> : undefined}
          name={visualsService.sourceLabel}
          panels={VISUALS_EXPLORER_PANELS}
          overlay={
            iconService.isShown ? (
              <IconDragArea settings={iconService.settings} onChange={iconService.changeSettings} />
            ) : undefined
          }
          unavailableReason={iconService.isShown ? "The icon view sets its own" : undefined}
          tree={isBrowsing ? <VisualsMenu /> : undefined}
          isLoading={visualsService.visual.isLoading}
          error={visualsService.visual.error?.message}
          onRetry={visualsService.retry}
          onBack={onBack}
          onBrowse={isBrowsing ? undefined : onBrowse}
          onDeselect={isBrowsing ? onDeselect : null}
        />
      }
    />
  );
}
