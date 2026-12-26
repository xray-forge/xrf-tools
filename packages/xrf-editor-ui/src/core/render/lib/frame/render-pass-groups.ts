import { RenderPassCost } from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * Row of the GPU readout: one pass, or a run of related passes summed.
 */
export interface IRenderPassGroup {
  /** Name of the pass, or the words every pass of the run starts with. */
  name: string;
  /** Number of passes summed, one for a single pass. */
  count: number;
  /** Mean GPU time a frame, in milliseconds, summed over the passes. */
  gpuTime: number;
}

/**
 * Fewest passes in a row with the same first word that are summed.
 */
const LEAST_GROUPED: number = 3;

/**
 * Returns the words two pass names both start with.
 */
function toSharedWords(first: ReadonlyArray<string>, second: ReadonlyArray<string>): ReadonlyArray<string> {
  const shared: Array<string> = [];

  for (
    let index: number = 0;
    index < Math.min(first.length, second.length) && first[index] === second[index];
    index++
  ) {
    shared.push(first[index]);
  }

  return shared;
}

/**
 * Groups the passes into the rows of the GPU readout.
 *
 * At least three passes in a row that share their first word become one row, named by the words they all share.
 *
 * @param passes - Cost of each pass, in frame order.
 */
export function groupRenderPassCosts(passes: ReadonlyArray<RenderPassCost>): ReadonlyArray<IRenderPassGroup> {
  const groups: Array<IRenderPassGroup> = [];
  let index: number = 0;

  while (index < passes.length) {
    const words: ReadonlyArray<string> = passes[index].name.split(" ");
    let shared: ReadonlyArray<string> = words;
    let end: number = index + 1;

    while (end < passes.length && passes[end].name.split(" ")[0] === words[0]) {
      shared = toSharedWords(shared, passes[end].name.split(" "));
      end++;
    }

    const run: ReadonlyArray<RenderPassCost> = passes.slice(index, end);

    if (run.length >= LEAST_GROUPED) {
      groups.push({
        count: run.length,
        gpuTime: run.reduce((total: number, pass: RenderPassCost) => total + (pass.gpuTime ?? 0), 0),
        name: shared.join(" "),
      });
    } else {
      groups.push(...run.map((pass: RenderPassCost) => ({ count: 1, gpuTime: pass.gpuTime ?? 0, name: pass.name })));
    }

    index = end;
  }

  return groups;
}
