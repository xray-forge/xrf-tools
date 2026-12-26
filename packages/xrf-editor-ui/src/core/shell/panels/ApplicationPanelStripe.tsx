import { ReactElement, ReactNode } from "react";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { IFrameSide } from "@/core/shell/panels/use-frame-sides";

import { PanelStripeButton } from "./rail/PanelStripeButton";

interface IApplicationPanelStripeProps {
  frameSide: IFrameSide;
  /** Shell controls that open no panel, below its panels. */
  footer?: ReactNode;
}

/**
 * Stripe on one edge of the window frame: the tool's panels at the top, the shell's panels and controls at the bottom.
 *
 * It stays when a tool has no panels, so the frame keeps its shape between tools.
 */
export function ApplicationPanelStripe({
  frameSide: { side, toolPanels, shellPanels, activePanelId, onTogglePanel },
  footer,
}: IApplicationPanelStripeProps): ReactElement {
  return (
    <div className={"flex w-rail min-w-rail flex-col items-center gap-1.5 py-2"}>
      {toolPanels.map((panel: IShellPanel) => (
        <PanelStripeButton
          key={panel.id}
          panel={panel}
          side={side}
          isActive={panel.id === activePanelId}
          onTogglePanel={onTogglePanel}
        />
      ))}

      <div className={"grow"} />

      {shellPanels.map((panel: IShellPanel) => (
        <PanelStripeButton
          key={panel.id}
          panel={panel}
          side={side}
          isActive={panel.id === activePanelId}
          isShellOwned={true}
          onTogglePanel={onTogglePanel}
        />
      ))}

      {footer}
    </div>
  );
}
