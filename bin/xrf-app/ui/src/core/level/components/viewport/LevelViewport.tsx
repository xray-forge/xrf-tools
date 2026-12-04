import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { RenderSurface } from "@/core/render/components/RenderSurface";
import { NativeViewportService } from "@/core/render/services/native-viewport";

export type ILevelViewportProps = BaseComponentProps;

/** Somewhere to draw the open level: the tool's native viewport bound to a surface. */
export function LevelViewport({
  "data-testid": dataTestId = "level-viewport",
  id,
  className,
}: ILevelViewportProps): ReactElement {
  return (
    <RenderSurface data-testid={dataTestId} id={id} className={className} host={useInjection(NativeViewportService)} />
  );
}
