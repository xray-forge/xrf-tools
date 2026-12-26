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
  /** Noun for the drawn subject in the progress text, "level" by default. */
  subject?: string;
  /** Progress text for reading object models, when they are not a level's spawned objects. */
  objects?: string;
  /** Whether the subject is still being opened, before any of it is read. */
  isLoading: boolean;
}

/**
 * Cover that hides the viewport and takes its pointer until the level or scene is fully drawn.
 *
 * After a renderer failure it stays and shows the reason.
 */
export function LevelViewportCover({
  "data-testid": dataTestId = "level-viewport-cover",
  id,
  className,
  subject = "level",
  objects,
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
    label = `${describeLevelLoad(load, objects)}…`;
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
