import { useInjection } from "@wirestate/react";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback, useMemo } from "react";

import { useToolBusy, useToolDocument } from "@/core/shell/lifecycle";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { TexturePreviewLayout } from "@/core/textures/components/workspace/TexturePreviewLayout";
import { ITexturePreviewComparison } from "@/core/textures/lib/texture-preview";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TEXTURES_EDITOR_PANELS } from "@/tools/textures-editor/components/panels/textures-editor-panels";
import { TextureBumpService } from "@/tools/textures-editor/services/texture-bump";
import { TextureEncodingService } from "@/tools/textures-editor/services/texture-encoding";
import { TextureSaveService } from "@/tools/textures-editor/services/texture-save";
import { TextureSaveAsService } from "@/tools/textures-editor/services/texture-save-as";

import { describeEditedTextureStatus } from "./TexturesEditorWorkspace.utils";

/**
 * The workbench: one texture, what it is, and what an operation would make of it.
 */
export function TexturesEditorWorkspace({
  "data-testid": dataTestId = "textures-editor-workspace",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);
  const saveService: TextureSaveService = useInjection(TextureSaveService);
  const encodingService: TextureEncodingService = useInjection(TextureEncodingService);
  const bumpService: TextureBumpService = useInjection(TextureBumpService);
  const saveAsService: TextureSaveAsService = useInjection(TextureSaveAsService);

  const description: Nullable<TextureDescription> = selectionService.selected.value;

  // A generated pair is written to disk the moment its job finishes, and a comparison is a job the backend keeps
  // running, so both hold the editor open as a save or a copy does.
  const isBusy: boolean =
    saveService.saving.isRunning ||
    saveAsService.saveAs.isRunning ||
    encodingService.compare.isRunning ||
    bumpService.generate.isRunning;

  const panels: Array<IShellPanel> = useMemo(() => TEXTURES_EDITOR_PANELS, []);

  // Only while the texture is to hold other than its file does. Weighing alone puts numbers in a panel; choosing a
  // format, or undoing past a save that wrote one, is what says somebody wants to look at what it does to the picture.
  const comparison: Nullable<ITexturePreviewComparison> = encodingService.preview.isIdle
    ? null
    : { label: encodingService.chosenReport?.label ?? "As read", preview: encodingService.preview };

  const onBack = useCallback(() => selectionService.clear(), [selectionService]);

  useToolBusy(isBusy);
  useToolDocument(saveService.published);

  return (
    <TexturePreviewLayout
      data-testid={dataTestId}
      id={id}
      className={className}
      panels={panels}
      status={describeEditedTextureStatus(description)}
      comparison={comparison}
      onBack={onBack}
    />
  );
}
