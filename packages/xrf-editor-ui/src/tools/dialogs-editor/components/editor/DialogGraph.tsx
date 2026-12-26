import { DialogDescriptor } from "@xrf/ipc/types/xrf-dialog";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { GraphCanvas, TGraphEdge, TGraphNode } from "@xrf/ui/graph";
import { NodeTypes, OnSelectionChangeParams, useEdgesState, useNodesState } from "@xyflow/react";
import { ReactElement, useCallback, useEffect, useEffectEvent, useMemo } from "react";

import { DialogGraphNode, DialogPhraseGraphNode } from "@/tools/dialogs-editor/components/editor/DialogGraphNode";
import { buildDialogGraph, EDialogGraphNodeType, IDialogGraph } from "@/tools/dialogs-editor/lib";

const NODE_TYPES: NodeTypes = {
  [EDialogGraphNodeType.DIALOG]: DialogGraphNode,
  [EDialogGraphNodeType.PHRASE]: DialogPhraseGraphNode,
};

/**
 * Marks one node as selected, since a canvas given no selected node reports its selection cleared.
 */
function toSeededNodes(nodes: Array<TGraphNode>, nodeId: Nullable<string>): Array<TGraphNode> {
  return nodes.map((node: TGraphNode) => (node.id === nodeId ? { ...node, selected: true } : node));
}

export interface IDialogGraphProps extends BaseComponentProps {
  dialog: DialogDescriptor;
  /** Inspected node, selected when the canvas starts and when the graph is rebuilt. */
  selectedNodeId: Nullable<string>;
  /** Called with the node the canvas selected, or null when the selection was cleared. */
  onSelect: (nodeId: Nullable<string>) => void;
}

/**
 * Canvas that draws one dialog as a layered graph.
 */
export function DialogGraph({
  "data-testid": dataTestId = "dialog-graph",
  id,
  className,
  dialog,
  selectedNodeId,
  onSelect,
}: IDialogGraphProps): ReactElement {
  const graph: IDialogGraph = useMemo(() => buildDialogGraph(dialog), [dialog]);

  const [nodes, setNodes, onNodesChange] = useNodesState<TGraphNode>(toSeededNodes(graph.nodes, selectedNodeId));
  const [edges, setEdges, onEdgesChange] = useEdgesState<TGraphEdge>(graph.edges);

  // Reads the selection only on a rebuild: setting the nodes on every click would undo the user's dragging.
  const onRebuild = useEffectEvent((rebuilt: IDialogGraph) => {
    setNodes(toSeededNodes(rebuilt.nodes, selectedNodeId));
    setEdges(rebuilt.edges);
  });

  // The canvas owns the selection, and a second copy would drift from its clicks, marquees and key moves.
  const onSelectionChange = useCallback(
    ({ nodes: selected }: OnSelectionChangeParams) => onSelect(selected[0]?.id ?? null),
    [onSelect]
  );

  // `useNodesState` reads its argument only once, so each new graph has to be set.
  useEffect(() => onRebuild(graph), [graph]);

  return (
    <GraphCanvas
      data-testid={dataTestId}
      id={id}
      className={className}
      nodes={nodes}
      edges={edges}
      nodeTypes={NODE_TYPES}
      isConnectable={false}
      onSelectionChange={onSelectionChange}
      onNodesChange={onNodesChange}
      onEdgesChange={onEdgesChange}
    />
  );
}
