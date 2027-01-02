import type { IArea } from "#/areas/area";
import { CLI_AREA } from "#/areas/cli";
import { EDITOR_AREA } from "#/areas/editor";
import { GAME_AREA } from "#/areas/game";
import { SCRIPTING_AREA } from "#/areas/scripting";
import { START_AREA } from "#/areas/start";

/**
 * Areas in the order of the top bar.
 */
export const AREAS: ReadonlyArray<IArea> = [START_AREA, CLI_AREA, EDITOR_AREA, GAME_AREA, SCRIPTING_AREA];

/**
 * Returns the title of the area that holds a page, or null for a page outside every area, such as the home page.
 *
 * @param path - Address of the page within the site, without a leading slash.
 */
export function getAreaTitle(path: string): string | null {
  const id: string = path.split("/")[0];

  return AREAS.find((area) => area.id === id)?.title ?? null;
}
