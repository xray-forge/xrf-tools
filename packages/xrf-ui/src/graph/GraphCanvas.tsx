import {
  Background,
  ColorMode,
  Controls,
  EdgeTypes,
  NodeTypes,
  OnConnect,
  OnEdgesChange,
  OnNodesChange,
  OnSelectionChangeFunc,
  ProOptions,
  ReactFlow,
  SelectionMode,
} from "@xyflow/react";
import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { useColorScheme } from "#/theme/styles";

import { TGraphEdge, TGraphNode } from "./graph.types";

import "@xyflow/react/dist/style.css";

const PRO_OPTIONS: ProOptions = { hideAttribution: true };

// Middle button only: a left drag draws a selection box, and the right button stays free for a context menu.
const PAN_MOUSE_BUTTONS: Array<number> = [1];

interface IGraphCanvasProps extends BaseComponentProps {
  nodes: Array<TGraphNode>;
  edges: Array<TGraphEdge>;
  nodeTypes?: NodeTypes;
  edgeTypes?: EdgeTypes;
  /** Whether handles accept new links; a read-only canvas still draws them. */
  isConnectable?: boolean;
  /** Whether the first render frames the graph; turn it off when restoring a saved viewport. */
  isFitToView?: boolean;
  /** Overlays inside the viewport, such as a minimap or a legend. */
  children?: ReactNode;
  onNodesChange?: OnNodesChange;
  onEdgesChange?: OnEdgesChange;
  onConnect?: OnConnect;
  /** Reports the selection, which the canvas itself owns. */
  onSelectionChange?: OnSelectionChangeFunc;
}

/**
 * Node canvas shared by every graph surface.
 *
 * The wrapper sets a zero minimum size so that, as a flex item, it can shrink below its content.
 */
export function GraphCanvas({
  "data-testid": dataTestId = "graph-canvas",
  id,
  className,
  nodes,
  edges,
  nodeTypes,
  edgeTypes,
  onNodesChange,
  onEdgesChange,
  onConnect,
  onSelectionChange,
  isConnectable = true,
  isFitToView = true,
  children,
}: IGraphCanvasProps): ReactElement {
  const { mode } = useColorScheme();

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex h-full min-h-0 w-full min-w-0 grow", className)}>
      <ReactFlow
        forceColorMode={(mode ?? "system") as ColorMode}
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        edgeTypes={edgeTypes}
        nodesConnectable={isConnectable}
        proOptions={PRO_OPTIONS}
        fitView={isFitToView}
        selectionOnDrag={true}
        selectionMode={SelectionMode.Partial}
        panOnDrag={PAN_MOUSE_BUTTONS}
        elevateEdgesOnSelect={true}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onConnect={onConnect}
        onSelectionChange={onSelectionChange}
      >
        <Background gap={12} size={1} />
        <Controls position={"bottom-right"} />
        {children}
      </ReactFlow>
    </div>
  );
}
