import { readCliDescription } from "#/reference/cli/cli-description";
import { readGroupGuides } from "#/reference/cli/cli-guides";
import { createCliPages } from "#/reference/cli/cli-pages";
import { type IGameDescription, readGameDescription } from "#/reference/game/game-description";
import { createGamePages } from "#/reference/game/game-pages";
import type { IReferencePage } from "#/reference/reference-page";
import { createScriptingPages } from "#/reference/scripting/scripting-pages";

/**
 * Lists every page of the reference, each written from the description of its program.
 *
 * @param root - Directory of the site's package.
 */
export function listReferencePages(root: string): Array<IReferencePage> {
  const game: IGameDescription = readGameDescription(root);

  return [
    ...placeUnder(
      "cli",
      createCliPages(readCliDescription(root), (slug) => readGroupGuides(root, slug))
    ),
    ...placeUnder("game", createGamePages(game)),
    ...placeUnder("scripting", createScriptingPages(game.script)),
  ];
}

function placeUnder(area: string, pages: ReadonlyArray<IReferencePage>): Array<IReferencePage> {
  return pages.map(({ content, path }) => ({ path: `${area}/${path}`, content }));
}
