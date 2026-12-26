import { IconButton } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Tooltip } from "@xrf/ui/overlay";
import { RAIL_BUTTON_SX, RailButton } from "@xrf/ui/shell/rail-button";
import { getControlStateSx } from "@xrf/ui/theme/sx";
import { ReactElement, useCallback } from "react";

import { IShellPanel, TShellPanelSide } from "@/core/shell/panels/shell-panel";

interface IPanelStripeButtonProps extends BaseComponentProps {
  panel: IShellPanel;
  side: TShellPanelSide;
  isActive: boolean;
  /** Whether the shell owns the panel, which draws the button in the rail's gradient. */
  isShellOwned?: boolean;
  onTogglePanel: (id: string) => void;
}

/**
 * Button in a panel stripe that opens or closes its panel.
 */
export function PanelStripeButton({
  "data-testid": dataTestId = "panel-stripe-button",
  id,
  className,
  panel,
  side,
  isActive,
  isShellOwned = false,
  onTogglePanel,
}: IPanelStripeButtonProps): ReactElement {
  const placement: "left" | "right" = side === "left" ? "right" : "left";

  const onClick = useCallback(() => onTogglePanel(panel.id), [onTogglePanel, panel.id]);

  if (isShellOwned) {
    return (
      <RailButton
        label={panel.label}
        icon={panel.icon}
        tooltipPlacement={placement}
        isSelected={isActive}
        onClick={onClick}
      />
    );
  }

  return (
    <Tooltip title={panel.label} placement={placement}>
      <IconButton
        data-testid={dataTestId}
        aria-label={panel.label}
        aria-pressed={isActive}
        id={id}
        className={className}
        sx={[RAIL_BUTTON_SX, getControlStateSx(isActive)]}
        onClick={onClick}
      >
        {panel.icon}
      </IconButton>
    </Tooltip>
  );
}
