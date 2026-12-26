import { useInjection } from "@wirestate/react";
import { SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback, useState } from "react";

import { describeLevelSource } from "@/core/level/lib/source/level-source";
import { LevelLoadService } from "@/core/level/services/level-load";
import { SessionTool } from "@/core/session/components/SessionTool";

import { LevelViewerOpenForm } from "./components/LevelViewerOpenForm";
import { LevelViewerWorkspace } from "./components/LevelViewerWorkspace";

/**
 * Tool that flies through a compiled level, shown once all of its sectors are read.
 *
 * A failed open shows its reason over the empty viewport with a retry; going back leads to the picker.
 */
export function LevelViewerTool({
  "data-testid": dataTestId = "level-viewer-tool",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const loadService: LevelLoadService = useInjection(LevelLoadService);

  const [isPickerOpen, setPickerOpen] = useState(false);

  const description: Nullable<SelectedLevelDescription> = loadService.level.value?.selected.value ?? null;

  const onBack = useCallback(() => setPickerOpen(true), []);

  const onFinished = useCallback(() => setPickerOpen(false), []);

  const onDeselect = useCallback(() => void loadService.close(), [loadService]);

  const onRetry = useCallback(() => void loadService.retry(), [loadService]);

  return (
    <SessionTool
      root={loadService.selection}
      isOpen={!isPickerOpen && (description !== null || loadService.level.isLoading || loadService.level.isFailed)}
      openForm={<LevelViewerOpenForm onFinished={onFinished} />}
      workspace={
        <LevelViewerWorkspace
          data-testid={dataTestId}
          id={id}
          className={className}
          name={description ? describeLevelSource(description.source) : null}
          pending={loadService.opening ? describeLevelSource(loadService.opening) : null}
          isLoading={loadService.level.isLoading}
          error={loadService.level.error?.message}
          onRetry={onRetry}
          onBack={onBack}
          onDeselect={onDeselect}
        />
      }
    />
  );
}
