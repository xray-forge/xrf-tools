import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { describeLevelLoad } from "@/core/level/lib/load/level-load-progress";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { NativeViewportService } from "@/core/render/services/native-viewport";

interface ILevelViewportCoverProps extends BaseComponentProps {
  /** What is drawn, as the cover names it while it waits: a level, a scene. */
  subject?: string;
  /** What the load does once the sectors and textures are in, where it is not a level's spawned objects and the rest. */
  rest?: string;
  /** Whether what is drawn is itself being opened, before any of it is read. */
  isLoading: boolean;
}

/**
 * Hides the viewport, taking its pointer, until a level or a scene is drawn with everything it opens with, so it never
 * assembles in view. After a renderer failure the cover stays and says why. It reads the tool's viewport host and
 * residency itself, so a load report redraws the cover alone.
 */
export function LevelViewportCover({
  "data-testid": dataTestId = "level-viewport-cover",
  id,
  className,
  subject = "level",
  rest,
  isLoading,
}: ILevelViewportCoverProps): ReactElement {
  const nativeViewportService: NativeViewportService = useInjection(NativeViewportService);
  const residencyService: LevelResidencyService = useInjection(LevelResidencyService);

  const { failure, load } = nativeViewportService;
  const isRevealed: boolean = residencyService.isRevealed;
  const isCovering: boolean = failure !== null || isLoading || !isRevealed;

  let label: string = `Preparing the ${subject}…`;

  if (isLoading) {
    label = `Opening ${subject}…`;
  } else if (load && !load.isReady) {
    label = `${describeLevelLoad(load, rest)}…`;
  }

  return (
    <div
      data-testid={dataTestId}
      id={id}
      aria-hidden={!isCovering}
      className={cn(
        "absolute inset-0 z-20 flex items-center justify-center bg-viewport-backdrop transition-opacity duration-300",
        isCovering ? "opacity-100" : "pointer-events-none opacity-0",
        className
      )}
    >
      {failure !== null ? <ErrorState title={"The renderer stopped"} description={failure} isOnViewport /> : null}

      {failure === null && isCovering ? <DelayedProgress isOnViewport={true} label={label} /> : null}
    </div>
  );
}
