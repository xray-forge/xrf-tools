import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode } from "react";

import { LevelViewportCover } from "@/core/level/components/viewport/LevelViewportCover";
import { RenderSurface } from "@/core/render/components/RenderSurface";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { LevelEditorViewportState } from "@/tools/xray-level-editor/components/viewport/LevelEditorViewportState";
import {
  ELevelEditorSceneBlank,
  toLevelEditorSceneBlank,
} from "@/tools/xray-level-editor/lib/render/level-editor-scene-blank";
import { LevelEditorHelpersService } from "@/tools/xray-level-editor/services/level-editor-helpers";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";

interface ILevelEditorViewportProps extends BaseComponentProps {
  /** Whether a scene is open; otherwise the viewport shows the last open's error or an empty state. */
  isOpen?: boolean;
  isLoading?: boolean;
  /** Reason the last open failed, shown with `onRetry` while no scene is open. */
  error?: string;
  /** Replaces the native viewport where there is no GPU, as in tests. */
  renderViewport?: (props: BaseComponentProps) => ReactNode;
  onRetry?: () => void;
}

/**
 * Native viewport of the open scene.
 *
 * A cover hides it until everything in the scene is resident, or shows the renderer's failure. A scene that draws
 * nothing shows the reason, and without a scene the viewport shows the open's error or an empty state.
 */
export function LevelEditorViewport({
  "data-testid": dataTestId = "level-editor-viewport",
  id,
  className,
  isOpen = false,
  isLoading = false,
  error,
  renderViewport,
  onRetry,
}: ILevelEditorViewportProps): ReactElement {
  const helpersService: LevelEditorHelpersService = useInjection(LevelEditorHelpersService);
  const viewportService: NativeViewportService = useInjection(NativeViewportService);
  const sceneService: LevelEditorSceneService = useInjection(LevelEditorSceneService);

  const blank: Nullable<ELevelEditorSceneBlank> = toLevelEditorSceneBlank(
    sceneService.objects.value,
    sceneService.drawing.value,
    sceneService.helpers.value,
    helpersService.helpers
  );

  return (
    <div data-testid={dataTestId} id={id} className={cn("relative flex min-h-0 min-w-0 flex-1", className)}>
      {renderViewport ? renderViewport({}) : <RenderSurface host={viewportService} />}

      {isOpen && !isLoading && blank ? <LevelEditorViewportState blank={blank} /> : null}

      {isOpen || isLoading ? (
        <LevelViewportCover subject={"scene"} objects={"Compiling the scene's objects"} isLoading={isLoading} />
      ) : (
        <LevelEditorViewportState error={error} onRetry={onRetry} />
      )}
    </div>
  );
}
