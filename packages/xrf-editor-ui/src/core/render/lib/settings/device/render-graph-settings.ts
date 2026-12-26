import { RenderGraphSettings } from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * Frame graph with every mechanism on, as frames normally compile.
 */
export const DEFAULT_RENDER_GRAPH_SETTINGS: Readonly<RenderGraphSettings> = {
  isCulling: true,
  isGrouping: true,
  isMerging: true,
  isPooling: true,
};

/**
 * Frame graph with every mechanism off: recorded serially, pass by pass, as a baseline for captures.
 */
export const SERIAL_RENDER_GRAPH_SETTINGS: Readonly<RenderGraphSettings> = {
  isCulling: false,
  isGrouping: false,
  isMerging: false,
  isPooling: false,
};

/**
 * Returns whether any mechanism of the frame graph is off.
 */
export function isRenderGraphBisected(graph: RenderGraphSettings): boolean {
  return !graph.isCulling || !graph.isGrouping || !graph.isMerging || !graph.isPooling;
}
