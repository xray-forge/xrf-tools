import { BaseComponentProps } from "@xrf/ui/element-types";
import { ITreeNode } from "@xrf/ui/tree";
import { ReactElement } from "react";

import { TextureBadgeMarks } from "@/tools/textures-explorer/components/tree/TextureBadgeMarks";
import { ITextureNode } from "@/tools/textures-explorer/lib/texture-catalog";

interface ITextureTreeLabelProps extends BaseComponentProps {
  /** Labelled node; only a leaf is a texture and has badges. */
  item: ITreeNode<ITextureNode>;
}

/**
 * Label of a tree row, with the badges of its texture.
 */
export function TextureTreeLabel({ item }: ITextureTreeLabelProps): ReactElement {
  if (!item.payload) {
    return <>{item.label}</>;
  }

  return (
    <div className={"flex min-w-0 items-center gap-1.5"}>
      <span className={"min-w-0 overflow-hidden text-ellipsis"}>{item.label}</span>

      <TextureBadgeMarks badges={item.payload.badges} />
    </div>
  );
}
