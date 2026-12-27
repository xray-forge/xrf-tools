import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { Optional } from "@xrf/types";
import { ITreeNode } from "@xrf/ui/tree";

/**
 * Skeleton node, mutable while the hierarchy is assembled.
 */
interface IBoneTreeNode extends ITreeNode<VisualBone> {
  payload: VisualBone;
  children: Array<IBoneTreeNode>;
}

/**
 * Builds the skeleton tree from parent names, with the bone name as the node id.
 *
 * OGF stores the hierarchy by name. A bone whose parent is missing, or whose parent would close a loop, becomes a root,
 * so every bone of a malformed skeleton can still be inspected.
 *
 * @param bones - Bones in file order.
 * @returns Root bones with their descendants.
 */
export function toBoneTree(bones: Array<VisualBone>): Array<ITreeNode<VisualBone>> {
  const nodes: Map<string, IBoneTreeNode> = new Map(
    bones.map((bone: VisualBone) => [bone.name, { id: bone.name, label: bone.name, payload: bone, children: [] }])
  );
  const parents: Map<IBoneTreeNode, IBoneTreeNode> = new Map();
  const roots: Array<IBoneTreeNode> = [];

  for (const bone of bones) {
    const node: IBoneTreeNode = nodes.get(bone.name) as IBoneTreeNode;
    const parent: Optional<IBoneTreeNode> = nodes.get(bone.parent);

    if (parent && !isWithinBone(parent, node, parents)) {
      parent.children.push(node);
      parents.set(node, parent);
    } else {
      roots.push(node);
    }
  }

  return roots;
}

/**
 * Returns whether a node is the given ancestor or stands below it, by the parents assigned so far.
 */
function isWithinBone(
  node: IBoneTreeNode,
  ancestor: IBoneTreeNode,
  parents: ReadonlyMap<IBoneTreeNode, IBoneTreeNode>
): boolean {
  for (let cursor: Optional<IBoneTreeNode> = node; cursor; cursor = parents.get(cursor)) {
    if (cursor === ancestor) {
      return true;
    }
  }

  return false;
}
