import { inject, Injectable, OnDeprovision, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, Observable, reaction, runInAction } from "@wirestate/mobx";
import { Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { OPEN_TOOL_HELP_KEYBIND_COMMAND } from "@/core/help/commands";
import { HOME_SCREEN, IHomeScreen } from "@/core/routing/home-screen";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { IToolHelp } from "@/core/routing/tool";

/**
 * Help of the current screen and whether it is open; changing the screen closes it.
 */
@Injectable()
export class HelpService {
  @Observable()
  public isOpen: boolean = false;

  private stopFollowing: Nullable<() => void> = null;

  public constructor(
    private readonly shellToolService: ShellToolService = inject(ShellToolService),
    private readonly home: IHomeScreen = inject(HOME_SCREEN)
  ) {}

  /**
   * Help of the open tool or the home screen, or null when there is none.
   */
  @Computed()
  public get help(): Nullable<IToolHelp> {
    const { tool, isHome } = this.shellToolService;

    if (tool) {
      return tool.help ?? null;
    }

    return isHome ? this.home.help : null;
  }

  /**
   * Whether the current screen has help; without it the button and the shortcut are off.
   */
  @Computed()
  public get hasHelp(): boolean {
    return this.help !== null;
  }

  @OnProvision()
  public onProvision(): void {
    this.stopFollowing?.();
    // Another screen has other help, so the open one closes.
    this.stopFollowing = reaction(
      () => this.help,
      () => this.close()
    );
  }

  @OnDeprovision()
  public onDeprovision(): void {
    this.stopFollowing?.();
    this.stopFollowing = null;

    runInAction(() => {
      this.isOpen = false;
    });
  }

  @BoundAction()
  public close(): void {
    this.isOpen = false;
  }

  /**
   * Opens the help of the current screen.
   */
  @KeybindCommand(OPEN_TOOL_HELP_KEYBIND_COMMAND, { isEnabled: (service: HelpService) => service.hasHelp })
  @BoundAction()
  public open(): void {
    this.isOpen = true;
  }
}
