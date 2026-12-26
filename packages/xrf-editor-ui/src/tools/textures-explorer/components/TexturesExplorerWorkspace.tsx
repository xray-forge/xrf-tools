import { useInjection } from "@wirestate/react";
import { TextureCatalog } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";
import { IEditorLocation } from "@xrf/ui/editor/toolbar";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { ReactElement, useCallback, useMemo, useState } from "react";

import { describeRoots } from "@/core/assets/lib/roots";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { TexturePreviewLayout } from "@/core/textures/components/workspace/TexturePreviewLayout";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { selectUnreadTexturesLtx } from "@/tools/textures-explorer/lib/texture-catalog";
import { TextureCatalogService } from "@/tools/textures-explorer/services/texture-catalog.service";

import { createTexturesExplorerPanels } from "./panels/textures-explorer-panels";
import { describeTexturesStatus } from "./TexturesExplorerWorkspace.utils";

/**
 * Workspace of a browsing session: the texture tree, the selected texture and the totals of the roots.
 */
export function TexturesExplorerWorkspace({
  "data-testid": dataTestId = "textures-explorer-workspace",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const catalogService: TextureCatalogService = useInjection(TextureCatalogService);
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);

  const [isLtxNoticeDismissed, setLtxNoticeDismissed] = useState<boolean>(false);

  const catalog: Nullable<TextureCatalog> = catalogService.catalog.value;
  const isBrowsing: boolean = catalogService.isBrowsing;

  // A `textures.ltx` can declare bumps too, so the user is warned that the ones shown may be incomplete.
  const texturesLtx: Nullable<string> = selectUnreadTexturesLtx(catalog);
  const isLtxNoticeShown: boolean = Boolean(texturesLtx) && !isLtxNoticeDismissed;

  const panels: Array<IShellPanel> = useMemo(() => createTexturesExplorerPanels(isBrowsing), [isBrowsing]);

  // Shown in the toolbar while no texture is selected.
  const sessionLocation: Nullable<IEditorLocation> = catalog ? { path: describeRoots(catalog.roots) } : null;
  const onBack = useCallback(() => void catalogService.close(), [catalogService]);

  const onDeselect = useCallback(() => selectionService.clear(), [selectionService]);

  return (
    <TexturePreviewLayout
      data-testid={dataTestId}
      id={id}
      className={className}
      panels={panels}
      // Counts the nodes of the tree, not the listed entries, since the halves of a declared pair have no rows.
      status={describeTexturesStatus(catalog, catalogService.nodes.length, catalogService.summaries.value?.length ?? 0)}
      sessionLocation={sessionLocation}
      banner={
        isLtxNoticeShown ? (
          <Alert
            severity={"info"}
            closeText={"Dismiss textures.ltx notice"}
            onClose={() => setLtxNoticeDismissed(true)}
          >
            {`Bump and detail declarations are read from .thm files only. ${texturesLtx} declares them too, and is ` +
              "not read here."}
          </Alert>
        ) : null
      }
      onDeselect={onDeselect}
      onBack={onBack}
    />
  );
}
