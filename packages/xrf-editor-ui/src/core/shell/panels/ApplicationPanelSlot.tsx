import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { PanelResizer } from "@/core/shell/panels/PanelResizer";
import { IFrameSide } from "@/core/shell/panels/use-frame-sides";

interface IApplicationPanelSlotProps {
  frameSide: IFrameSide;
}

/**
 * Docked panel on one side of the content, with the handle that resizes it.
 *
 * The content scrolls in its own box, so the absolutely positioned handle does not scroll with it.
 */
export function ApplicationPanelSlot({
  frameSide: { side, activePanel, width, onResize },
}: IApplicationPanelSlotProps): ReactElement {
  if (!activePanel) {
    return <></>;
  }

  return (
    <div
      data-testid={`application-panel-slot-${side}`}
      data-panel-side={side}
      className={cn(
        "relative flex min-h-0 flex-col border-divider surface-frame",
        side === "left" ? "border-r" : "border-l"
      )}
      // The width is set by the user's drag and the window's budget.
      style={{ minWidth: width, width }}
    >
      <div className={"min-h-0 grow overflow-y-auto"}>{activePanel.render()}</div>

      <PanelResizer side={side} width={width} onResize={onResize} />
    </div>
  );
}
