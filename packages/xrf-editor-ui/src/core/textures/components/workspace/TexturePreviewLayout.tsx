import { useInjection } from "@wirestate/react";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";
import { EditorFileHeader } from "@xrf/ui/editor/file-header";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { IEditorLocation } from "@xrf/ui/editor/toolbar";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, ReactNode, useEffect } from "react";

import { useShellPanels, useShellStatus } from "@/core/shell/contributions";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { TexturePreview } from "@/core/textures/components/preview/TexturePreview";
import { describeTextureCaption, describeTextureName } from "@/core/textures/lib/texture-caption";
import { ITexturePreviewComparison } from "@/core/textures/lib/texture-preview";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureSurfaceService } from "@/core/textures/services/texture-surface";
import { TextureViewService } from "@/core/textures/services/texture-view";

import { TextureWorkspaceToolbar } from "./TextureWorkspaceToolbar";

interface ITexturePreviewLayoutProps extends BaseComponentProps {
  /** Panels the tool offers. */
  panels: Array<IShellPanel>;
  /** Status bar segments about the session. */
  status: Array<string>;
  /** Notice about the session, shown above the viewport. */
  banner?: ReactNode;
  /** Leaves the session. */
  onBack: () => void;
  /** Another encoding of the open texture to show beside it, or null for none. */
  comparison?: Nullable<ITexturePreviewComparison>;
  /**
   * Location shown in the toolbar's breadcrumb, or null for none.
   */
  sessionLocation?: Nullable<IEditorLocation>;
  /** Closes the open texture but not the session; when given, a file header with a close button is shown. */
  onDeselect?: Nullable<() => void>;
}

/**
 * Workspace both texture tools share: the toolbar, the preview and the panels.
 */
export function TexturePreviewLayout({
  "data-testid": dataTestId = "texture-preview-layout",
  id,
  className,
  panels,
  status,
  banner,
  comparison = null,
  sessionLocation = null,
  onDeselect = null,
  onBack,
}: ITexturePreviewLayoutProps): ReactElement {
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);
  const surfaceService: TextureSurfaceService = useInjection(TextureSurfaceService);
  const viewService: TextureViewService = useInjection(TextureViewService);

  const description: Nullable<TextureDescription> = selectionService.selected.value;

  // Loaded for the open texture here, since the channels panel needs its pair whether or not the lit surface is shown.
  useEffect(() => {
    if (description) {
      void surfaceService.load(description);
    } else {
      surfaceService.clear();
    }
  }, [surfaceService, description]);

  useEffect(() => () => surfaceService.clear(), [surfaceService]);

  useShellPanels(() => panels, [panels]);

  useShellStatus(status);

  return (
    <EditorLayout
      data-testid={dataTestId}
      id={id}
      className={className}
      toolbar={
        <TextureWorkspaceToolbar
          location={sessionLocation}
          options={viewService.options}
          lighting={viewService.lighting}
          hasBump={Boolean(description?.material?.bump)}
          onChangeOptions={viewService.setOptions}
          onChangeLighting={viewService.setLighting}
          onBack={onBack}
        />
      }
      banner={banner}
    >
      <div className={"flex min-h-0 min-w-0 grow flex-col"}>
        {onDeselect && description ? (
          <EditorFileHeader
            data-testid={"texture-file-header"}
            name={describeTextureName(description)}
            caption={describeTextureCaption(description.base)}
            closeLabel={"Close texture"}
            closeDescription={"Clear the selection and close this texture"}
            onClose={onDeselect}
          />
        ) : null}

        <div className={"flex min-h-0 min-w-0 grow overflow-hidden"}>
          <TexturePreview comparison={comparison} />
        </div>
      </div>
    </EditorLayout>
  );
}
