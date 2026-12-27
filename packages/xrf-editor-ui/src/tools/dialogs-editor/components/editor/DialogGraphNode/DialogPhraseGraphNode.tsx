import { BaseComponentProps } from "@xrf/ui/element-types";
import { TGraphNode } from "@xrf/ui/graph";
import { NodeProps } from "@xyflow/react";
import { ReactElement } from "react";

import { IDialogGraphNodeData } from "@/tools/dialogs-editor/lib";

import { DialogGraphNodeFrame } from "./DialogGraphNodeFrame";

/**
 * Returns the accent colour of a phrase: unresolved text first, then whether the conversation leads to it.
 */
function toPhraseAccent(data: IDialogGraphNodeData): string {
  if (data.isUnresolved) {
    return "warning.main";
  }

  // Dimmed when nothing leads here.
  return data.hasIncoming ? "divider" : "text.disabled";
}

/**
 * Node of one phrase: its text and the elements it carries.
 */
export function DialogPhraseGraphNode({
  "data-testid": dataTestId = "dialog-phrase-graph-node",
  id,
  className,
  data,
  selected,
}: NodeProps<TGraphNode<IDialogGraphNodeData>> & BaseComponentProps): ReactElement {
  return (
    <DialogGraphNodeFrame
      data-testid={dataTestId}
      id={id}
      className={className}
      data={data}
      isSelected={Boolean(selected)}
      accent={toPhraseAccent(data)}
      hasSource
      hasTarget
    />
  );
}
