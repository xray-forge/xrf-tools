import { EdgeLabel, Graph, GraphLabel, layout, NodeLabel } from "@dagrejs/dagre";

import { GRAPH_LAYOUT_DEFAULTS, IGraphLayoutOptions, TGraphEdge, TGraphNode } from "./graph.types";

/**
 * Positions nodes as a layered graph, in one pass.
 *
 * @param nodes - Nodes to place; their existing positions are ignored.
 * @param edges - Edges that decide the ranks; one naming an absent node is skipped.
 * @param options - Direction, gaps and the fallback size of unmeasured nodes.
 * @returns Copies of the nodes, in the same order, with computed positions.
 */
export function layoutGraphNodes<TNode extends TGraphNode>(
  nodes: ReadonlyArray<TNode>,
  edges: ReadonlyArray<TGraphEdge>,
  options: IGraphLayoutOptions = {}
): Array<TNode> {
  const { direction, nodeHeight, nodeSeparation, nodeWidth, rankSeparation }: Required<IGraphLayoutOptions> = {
    ...GRAPH_LAYOUT_DEFAULTS,
    ...options,
  };

  if (!nodes.length) {
    return [];
  }

  const graph: Graph<GraphLabel, NodeLabel, EdgeLabel> = new Graph({ directed: true });

  graph.setGraph({ nodesep: nodeSeparation, rankdir: direction, ranksep: rankSeparation });
  graph.setDefaultEdgeLabel(() => ({}));

  for (const node of nodes) {
    // Prefers the measured size, then the declared one: with the fallback, a taller node would overlap the next rank.
    graph.setNode(node.id, {
      height: node.measured?.height ?? node.height ?? nodeHeight,
      width: node.measured?.width ?? node.width ?? nodeWidth,
    });
  }

  // Skips an edge to an absent node, for which dagre would invent a node with its own rank and shift the real ones.
  for (const edge of edges) {
    if (graph.hasNode(edge.source) && graph.hasNode(edge.target)) {
      graph.setEdge(edge.source, edge.target);
    }
  }

  layout(graph);

  return nodes.map((node: TNode) => {
    const placed: NodeLabel = graph.node(node.id);

    // Dagre positions a node by its centre, the canvas by its top-left corner.
    return {
      ...node,
      position: {
        x: (placed.x ?? 0) - placed.width / 2,
        y: (placed.y ?? 0) - placed.height / 2,
      },
    };
  });
}
