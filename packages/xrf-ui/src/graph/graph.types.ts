import { Edge, Node } from "@xyflow/react";

/**
 * Node of an application graph, with a payload defined by the caller.
 */
export type TGraphNode<TData extends Record<string, unknown> = Record<string, unknown>> = Node<TData>;

export type TGraphEdge = Edge;

/**
 * Direction the ranks flow in: `TB` top to bottom, `LR` left to right.
 */
export type TGraphDirection = "TB" | "LR";

export interface IGraphLayoutOptions {
  direction?: TGraphDirection;
  /** Fallback size of a node the canvas has not measured yet, in pixels. */
  nodeWidth?: number;
  nodeHeight?: number;
  /** Gap between ranks along the flow direction, in pixels. */
  rankSeparation?: number;
  /** Gap between nodes of one rank, in pixels. */
  nodeSeparation?: number;
}

/**
 * Default layout options, sized for nodes with a line or two of text.
 *
 * Larger nodes should carry their own measured or declared size.
 */
export const GRAPH_LAYOUT_DEFAULTS: Required<IGraphLayoutOptions> = {
  direction: "TB",
  nodeHeight: 80,
  nodeSeparation: 40,
  nodeWidth: 220,
  rankSeparation: 90,
};
