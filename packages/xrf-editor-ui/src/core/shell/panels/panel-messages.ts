import { CommandType, QueryType } from "@wirestate/core";

import { TShellPanelSide } from "@/core/shell/panels/shell-panel";

/**
 * Side of the frame a command or query is about.
 */
export interface IPanelSideCommand {
  side: TShellPanelSide;
}

/**
 * Panel to show on one side.
 */
export interface IPanelSetActiveCommand extends IPanelSideCommand {
  panelId: string;
}

/**
 * Command that shows a panel in place of the one open on its side.
 */
export const PANEL_SET_ACTIVE_COMMAND: CommandType = Symbol("@/panel/set-active");

/**
 * Command that closes the panel open on one side.
 */
export const PANEL_CLOSE_COMMAND: CommandType = Symbol("@/panel/close");

/**
 * Query for the id of the panel open on a side, answered with null when the side is closed.
 */
export const PANEL_ACTIVE_QUERY: QueryType = Symbol("@/panel/active");
