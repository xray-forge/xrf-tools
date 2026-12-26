import { Injectable, OnDeprovision } from "@wirestate/core";
import { runInAction } from "@wirestate/mobx";

import { ShellContributions } from "@/core/shell/contributions/shell-contributions";
import { IMenuContribution } from "@/core/shell/menu/lib";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { isSameStatusSegment, TShellStatusSegment } from "@/core/shell/status-bar/shell-status-segment";

/**
 * Parts of the shell that accept contributions, by the type of their values.
 */
export interface IShellSlotValues {
  panels: IShellPanel;
  status: TShellStatusSegment;
  menus: IMenuContribution;
}

export type TShellSlot = keyof IShellSlotValues;

/**
 * Contributions to each part of the shell.
 */
export type TShellSlots = { readonly [S in TShellSlot]: ShellContributions<IShellSlotValues[S]> };

/**
 * Holds the panels, status segments and menu entries that the shell and the tools contribute.
 */
@Injectable()
export class ShellContributionsService implements TShellSlots {
  /** Panels by tool. */
  public readonly panels: ShellContributions<IShellPanel> = new ShellContributions();

  /** Status segments by tool; publishing an unchanged one again redraws nothing. */
  public readonly status: ShellContributions<TShellStatusSegment> = new ShellContributions(isSameStatusSegment);

  /** Menu entries by tool, drawn within a section in the order their owners first published. */
  public readonly menus: ShellContributions<IMenuContribution> = new ShellContributions();

  @OnDeprovision()
  public onDeprovision(): void {
    runInAction(() => {
      this.panels.clear();
      this.status.clear();
      this.menus.clear();
    });
  }
}
