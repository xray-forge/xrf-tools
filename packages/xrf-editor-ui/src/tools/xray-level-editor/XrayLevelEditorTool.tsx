import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback, useState } from "react";

import { SessionTool } from "@/core/session/components/SessionTool";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";

import { LevelEditorOpenForm } from "./components/LevelEditorOpenForm";
import { LevelEditorWorkspace } from "./components/LevelEditorWorkspace";

/**
 * Level editor tool: opens a Level Editor scene for read-only inspection.
 *
 * A failed open shows its error in the viewport with a retry; going back leads to the open form.
 */
export function XrayLevelEditorTool({
  "data-testid": dataTestId = "level-editor-tool",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const sceneService: LevelEditorSceneService = useInjection(LevelEditorSceneService);

  const [isFormOpen, setFormOpen] = useState<boolean>(false);

  const path: Nullable<string> = sceneService.scene.value?.source.path ?? null;

  const onBack = useCallback(() => setFormOpen(true), []);

  const onFinished = useCallback(() => setFormOpen(false), []);

  const onClose = useCallback(() => void sceneService.close(), [sceneService]);

  const onRetry = useCallback(() => void sceneService.retry(), [sceneService]);

  return (
    <SessionTool
      root={sceneService.scene}
      isOpen={!isFormOpen && (path !== null || sceneService.scene.isLoading || sceneService.scene.state.isFailed)}
      openForm={<LevelEditorOpenForm onFinished={onFinished} />}
      workspace={
        <LevelEditorWorkspace
          data-testid={dataTestId}
          id={id}
          className={className}
          name={path}
          pending={sceneService.opening?.path ?? null}
          isLoading={sceneService.scene.isLoading}
          isStale={sceneService.isStale}
          error={sceneService.scene.error?.message}
          onRetry={onRetry}
          onBack={onBack}
          onClose={onClose}
        />
      }
    />
  );
}
