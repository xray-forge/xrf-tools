import { CommandBus, inject, Injectable } from "@wirestate/core";

import { KeybindCommand } from "@/core/commands";
import { FOCUS_SEARCH_KEYBIND_COMMAND } from "@/core/search/commands";
import { FOCUS_SEARCH_FIELD_COMMAND } from "@/core/search/lib";

/**
 * Handler of the home screen's commands while it is open.
 */
@Injectable()
export class HomeKeybindsService {
  public constructor(private readonly commandBus: CommandBus = inject(CommandBus)) {}

  /**
   * Focuses the catalog's search field.
   */
  @KeybindCommand(FOCUS_SEARCH_KEYBIND_COMMAND, {
    isEnabled: (service: HomeKeybindsService) => service.commandBus.hasHandler(FOCUS_SEARCH_FIELD_COMMAND),
  })
  public focusSearch(): void {
    this.commandBus.execute(FOCUS_SEARCH_FIELD_COMMAND, undefined, { optional: true });
  }
}
