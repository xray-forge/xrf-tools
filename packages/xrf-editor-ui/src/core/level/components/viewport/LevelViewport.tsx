import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { RenderSurface } from "@/core/render/components/RenderSurface";
import { NativeViewportService } from "@/core/render/services/native-viewport";

export type ILevelViewportProps = BaseComponentProps;

/**
 * Surface that the open level's native viewport draws into.
 */
export function LevelViewport({
  "data-testid": dataTestId = "level-viewport",
  id,
  className,
}: ILevelViewportProps): ReactElement {
  return (
    <RenderSurface data-testid={dataTestId} id={id} className={className} host={useInjection(NativeViewportService)} />
  );
}
