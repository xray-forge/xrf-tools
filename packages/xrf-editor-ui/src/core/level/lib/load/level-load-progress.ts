import { formatCount } from "@xrf/format";
import { RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";

/** What reading the models of a level's objects is, as the cover says it. */
const LEVEL_LOAD_OBJECTS: string = "Reading spawned objects";

/**
 * Each step is left for good once the renderer notes its part finished, and the textures come last: which there are is
 * known only as the models, lights and particles sampling them are read, so a count said earlier would grow and the
 * text would go back to it.
 *
 * @param load - How far the renderer has read the open level, short of ready.
 * @param objects - What reading the models of its objects is.
 * @returns What it is doing, as the cover says it: sectors first, then the objects' models, then whatever of the rest
 *   is still read, then the textures all of them sample.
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
 * @param step - What the load does.
 * @param done - How many it has done of it.
 * @param total - How many there are, none while that is not known.
 * @returns The step with its count, where it has one.
 */
function describeStep(step: string, done: number, total: number): string {
  return total > 0 ? `${step}, ${formatCount(done)} of ${formatCount(total)}` : step;
}
