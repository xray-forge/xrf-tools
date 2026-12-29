import { createCommandLinePages } from "#/reference/game/command-line-pages";
import { createConsolePages } from "#/reference/game/console-pages";
import { createDefinitionPages } from "#/reference/game/definition/definition-pages";
import { createEnvironmentPage } from "#/reference/game/environment-page";
import type { IGameDescription } from "#/reference/game/game-description";
import { createReadsPage } from "#/reference/game/reads-page";
import { createScriptPage } from "#/reference/game/script-page";
import { createSettingsPages } from "#/reference/game/settings-pages";
import type { IReferencePage } from "#/reference/reference-page";

/**
 * Creates every page of the game's reference, at addresses within its area.
 */
export function createGamePages(description: IGameDescription): Array<IReferencePage> {
  return [
    ...createCommandLinePages(description.launch),
    createEnvironmentPage(description.environment),
    ...createConsolePages(description.console),
    ...createSettingsPages(description.settings),
    ...createDefinitionPages(description.definitions),
    createScriptPage(description.script),
    createReadsPage(description.reads),
  ];
}
