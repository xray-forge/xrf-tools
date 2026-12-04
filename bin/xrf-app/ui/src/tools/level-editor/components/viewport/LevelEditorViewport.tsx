import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode } from "react";

import { LevelViewportCover } from "@/core/level/components/viewport/LevelViewportCover";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { RenderSurface } from "@/core/render/components/RenderSurface";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { LevelEditorViewportState } from "@/tools/level-editor/components/viewport/LevelEditorViewportState";
import {
  ELevelEditorSceneBlank,
  toLevelEditorSceneBlank,
} from "@/tools/level-editor/lib/render/level-editor-scene-blank";
import { LevelEditorHelpersService } from "@/tools/level-editor/services/level-editor-helpers";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";

interface ILevelEditorViewportProps extends BaseComponentProps {
  /** Whether a scene is open, which chooses its cover over why the last open failed; the surface draws regardless. */
  isOpen?: boolean;
  isLoading?: boolean;
  /** Why the last open failed, shown with `onRetry` while no scene is open. */
  error?: string;
  /** Draws the native viewport, for a surface with no GPU to give one - a test. */
  renderViewport?: (props: BaseComponentProps) => ReactNode;
  onRetry?: () => void;
}

/**
 * The native surface the open scene is drawn on.
 *
 * Covered while the scene opens and until everything it draws is resident, saying why where the renderer cannot draw
 * it; once read, while it draws nothing, saying why; and with the open's error while no scene is open.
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
  const residencyService: LevelResidencyService = useInjection(LevelResidencyService);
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
        <LevelViewportCover
          failure={viewportService.failure}
          isRevealed={residencyService.isRevealed}
          subject={"scene"}
          rest={"Compiling the scene's objects"}
          isLoading={isLoading}
        />
      ) : (
        <LevelEditorViewportState error={error} onRetry={onRetry} />
      )}
    </div>
  );
}
