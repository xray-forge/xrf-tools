import { readCliDescription } from "#/reference/cli/cli-description";
import { createCliPages } from "#/reference/cli/cli-pages";
import { readGameDescription } from "#/reference/game/game-description";
import { createGamePages } from "#/reference/game/game-pages";
import type { IReferencePage } from "#/reference/reference-page";

/**
 * Lists every page of the reference, each written from the description of its program.
 *
 * @param root - Directory of the site's package.
 */
export function listReferencePages(root: string): Array<IReferencePage> {
  return [
    ...placeUnder("cli", createCliPages(readCliDescription(root))),
    ...placeUnder("game", createGamePages(readGameDescription(root))),
  ];
}

function placeUnder(area: string, pages: ReadonlyArray<IReferencePage>): Array<IReferencePage> {
  return pages.map(({ content, path }) => ({ path: `${area}/${path}`, content }));
}
