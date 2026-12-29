import type { IGameEnvironmentVariable } from "#/reference/game/game-description";
import { writeEntry } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import { formatCode, formatProse } from "#/reference/reference-text";

/**
 * Creates the page of the environment variables that the game reads.
 */
export function createEnvironmentPage(variables: ReadonlyArray<IGameEnvironmentVariable>): IReferencePage {
  const entries: Array<string> = variables.map(({ about, default: unset, name, takes }) =>
    writeEntry({ name, id: name, default: unset, takes, about: formatProse(about) }, 2)
  );

  return {
    path: "environment-variables",
    content: `# Environment variables

Variables that the game reads when it starts, mostly to find the cause of a problem with the graphics. For everyday
changes, use the [settings](./settings/index.md).

Set a variable in the terminal before you start the game from it. In PowerShell:

${formatCode("powershell", '$env:XRF_RENDER_BACKEND = "vulkan"\nxrf-game --root C:\\Games\\xrf\\gamedata')}

It applies to every program started from that terminal until you close it. A value that the game does not accept is
logged as a warning, and the default applies.
${entries.join("")}`,
  };
}
