import { Injectable, OnDeprovision } from "@wirestate/core";
import { BoundAction, Computed, Observable, RefObservable, runInAction } from "@wirestate/mobx";
import { Nullable } from "@xrf/types";

import { IToolDescriptor } from "@/core/routing/tool";

/**
 * Function that leaves the open tool for the home screen at once.
 */
export type TShellToolLeave = () => void;

/**
 * Current screen of the window: a tool, the home screen, or neither on an unknown route.
 *
 * The window frame keeps it current while mounted, so code outside React can read which tool is open and leave it.
 */
@Injectable()
export class ShellToolService {
  /** Open tool, or null on the home screen and on an unknown route. */
  @RefObservable()
  public tool: Nullable<IToolDescriptor> = null;

  /** Whether the home screen is open. */
  @Observable()
  public isHome: boolean = false;

  private leave: Nullable<TShellToolLeave> = null;

  /**
   * Whether a tool is open.
   */
  @Computed()
  public get isToolOpen(): boolean {
    return this.tool !== null;
  }

  @OnDeprovision()
  public onDeprovision(): void {
    runInAction(() => {
      this.tool = null;
      this.isHome = false;
      this.leave = null;
    });
  }

  /**
   * Sets the screen the current route shows.
   *
   * @param tool - Tool of the route, or null when it has none.
   * @param isHome - Whether the route is the home screen.
   * @param leave - Leaves the route for the home screen.
   */
  @BoundAction()
  public follow(tool: Nullable<IToolDescriptor>, isHome: boolean, leave: TShellToolLeave): void {
    this.tool = tool;
    this.isHome = isHome;
    this.leave = leave;
  }

  /**
   * Clears the screen when the frame that set it unmounts.
   *
   * @param leave - Function the frame passed to `follow`; a newer frame's screen is kept.
   */
  @BoundAction()
  public release(leave: TShellToolLeave): void {
    if (this.leave === leave) {
      this.tool = null;
      this.isHome = false;
      this.leave = null;
    }
  }

  /**
   * Leaves the open tool for the home screen at once, without asking about unsaved work.
   */
  @BoundAction()
  public close(): void {
    if (this.tool !== null) {
      this.leave?.();
    }
  }
}
