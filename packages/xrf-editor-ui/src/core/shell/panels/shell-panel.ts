import { ReactNode } from "react";

/**
 * Side of the frame a panel is docked on.
 */
export type TShellPanelSide = "left" | "right";

export interface IShellPanel {
  id: string;
  label: string;
  icon: ReactNode;
  /** Side of the frame: left to browse, right to inspect. */
  side?: TShellPanelSide;
  isOpenByDefault?: boolean;
  render: () => ReactNode;
}

/**
 * Selects the panels of one side, in declaration order.
 *
 * @param panels - Panels to filter.
 * @param side - Side to select.
 */
export function selectPanelsOnSide(panels: ReadonlyArray<IShellPanel>, side: TShellPanelSide): Array<IShellPanel> {
  return panels.filter((panel: IShellPanel) => (panel.side ?? "right") === side);
}
