import { formatCount } from "@xrf/format";
import { RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * Progress text for reading a level's object models.
 */
const LEVEL_LOAD_OBJECTS: string = "Reading spawned objects";

/**
 * Describes the current loading step of a level or scene.
 *
 * The steps are sectors, object models, then grass, lights and particles, and textures last. The number of textures is
 * known only after everything that samples them is read, so an earlier count would grow.
 *
 * @param load - Load report that is not ready yet.
 * @param objects - Text for the step that reads object models.
 * @returns The step, with its count where one is known.
 */
export function describeLevelLoad(load: RenderLoadReport, objects: string = LEVEL_LOAD_OBJECTS): string {
  const { grass, lights, particles, sectors, spawn } = load.durations;

  if (sectors === null) {
    return describeStep("Reading sectors", load.sectors, load.sectorsTotal);
  }

  if (spawn === null) {
    return describeStep(objects, load.models, load.modelsTotal);
  }

  if (grass === null || lights === null || particles === null) {
    return "Reading grass, lights and particles";
  }

  return describeStep("Uploading textures", load.textures, load.texturesTotal);
}

/**
 * Formats a step with its count.
 *
 * @param step - Step text.
 * @param done - Items finished.
 * @param total - Items in all, or zero while unknown.
 * @returns The step, with the count when the total is known.
 */
function describeStep(step: string, done: number, total: number): string {
  return total > 0 ? `${step}, ${formatCount(done)} of ${formatCount(total)}` : step;
}
