import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useEffect, useRef } from "react";

import { IRenderSurfaceHost } from "@/core/render/lib/surface/render-surface-host";

export interface IRenderSurfaceProps extends BaseComponentProps {
  /** Host that draws into the element. */
  host: IRenderSurfaceHost;
}

/**
 * Element a host draws into while mounted.
 */
export function RenderSurface({
  "data-testid": dataTestId = "render-surface",
  id,
  className,
  host,
}: IRenderSurfaceProps): ReactElement {
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (containerRef.current) {
      host.attach(containerRef.current);
    }

    return () => host.detach();
  }, [host]);

  return (
    <div data-testid={dataTestId} id={id} className={cn(className, "h-full w-full select-none")} ref={containerRef} />
  );
}
