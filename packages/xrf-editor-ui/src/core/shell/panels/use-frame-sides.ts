import { Nullable } from "@xrf/types";

import { TShellContributionTool } from "@/core/shell/contributions/shell-contributions";
import {
  IShellContributed,
  useShellContributions,
  useShellContributionTool,
} from "@/core/shell/contributions/use-shell-contributions";
import { IShellPanel, selectPanelsOnSide, TShellPanelSide } from "@/core/shell/panels/shell-panel";
import { IPanelSelection, usePanelSelection } from "@/core/shell/panels/use-panel-selection";
import { IPanelWidth, usePanelWidth } from "@/core/shell/panels/use-panel-width";

interface ISideSelection extends IPanelSelection {
  toolPanels: Array<IShellPanel>;
  shellPanels: Array<IShellPanel>;
}

/**
 * Collects the panels of one side and which of them is open.
 *
 * @param side - Side of the frame.
 * @param panels - Panels published for the open tool and the shell.
 * @param tool - Tool the choice is remembered for.
 */
function useSideSelection(
  side: TShellPanelSide,
  panels: IShellContributed<IShellPanel>,
  tool: TShellContributionTool
): ISideSelection {
  const toolPanels: Array<IShellPanel> = selectPanelsOnSide(panels.tool, side);
  const shellPanels: Array<IShellPanel> = selectPanelsOnSide(panels.shell, side);
  const selection: IPanelSelection = usePanelSelection(side, [...toolPanels, ...shellPanels], tool);

  return { ...selection, toolPanels, shellPanels };
}

/**
 * Combines a side's panels and width into the side the frame draws.
 *
 * @param side - Side of the frame.
 * @param selection - Panels of the side and which is open.
 * @param sizing - Width of the side's slot.
 */
function toFrameSide(side: TShellPanelSide, selection: ISideSelection, sizing: IPanelWidth): IFrameSide {
  return { side, ...selection, ...sizing };
}

/**
 * One side of the frame: the panels of its stripe, the open one and the width of its slot.
 */
export interface IFrameSide {
  side: TShellPanelSide;
  /** Open tool's panels, at the top of the stripe. */
  toolPanels: ReadonlyArray<IShellPanel>;
  /** Shell's own panels, at the bottom of the stripe. */
  shellPanels: ReadonlyArray<IShellPanel>;
  activePanel: Nullable<IShellPanel>;
  activePanelId: Nullable<string>;
  /** Width of the slot in CSS pixels, within the budget the open sides share. */
  width: number;
  onOpenPanel: (id: string) => void;
  onTogglePanel: (id: string) => void;
  onResize: (width: number) => void;
}

/**
 * Both sides of the frame.
 */
export type TFrameSides = Readonly<Record<TShellPanelSide, IFrameSide>>;

/**
 * Builds both sides of the frame from the published panels.
 *
 * Each tool remembers its own open panels, and the two slots share one width budget.
 */
export function useFrameSides(): TFrameSides {
  const panels: IShellContributed<IShellPanel> = useShellContributions("panels");
  const tool: TShellContributionTool = useShellContributionTool();

  const left: ISideSelection = useSideSelection("left", panels, tool);
  const right: ISideSelection = useSideSelection("right", panels, tool);

  const openCount: number = (left.activePanel ? 1 : 0) + (right.activePanel ? 1 : 0);
  const leftSizing: IPanelWidth = usePanelWidth("left", openCount);
  const rightSizing: IPanelWidth = usePanelWidth("right", openCount);

  return { left: toFrameSide("left", left, leftSizing), right: toFrameSide("right", right, rightSizing) };
}
