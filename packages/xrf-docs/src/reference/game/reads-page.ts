import type { IGameRead } from "#/reference/game/game-description";
import { createSchemaEntries } from "#/reference/game/schema-entries";
import { writeEntry } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import { formatProse } from "#/reference/reference-text";

/**
 * Creates the page of what a tool can read from a running game.
 */
export function createReadsPage(reads: ReadonlyArray<IGameRead>): IReferencePage {
  const entries: Array<string> = reads.flatMap(({ about, input, name }) => [
    writeEntry({ name, id: name, about: formatProse(about) }, 2),
    ...createSchemaEntries(input, name).map((entry) => writeEntry(entry, 3)),
  ]);

  return {
    path: "bridge-reads",
    content: `# Bridge reads

What a tool can read from a running game over the bridge, with \`game_read\`. Every run answers them, paused or not.
${entries.join("")}`,
  };
}
