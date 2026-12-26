import { Optional } from "@xrf/types";
import { ITreeNode } from "@xrf/ui/tree";

/**
 * Separator of the tokens in a motion name.
 */
const NAME_SEPARATOR: string = "_";

/**
 * Id prefix of a group node, so a group and a motion with the same name do not collide.
 */
const GROUP_ID_PREFIX: string = "family:";

/**
 * Id prefix of a motion node.
 */
const MOTION_ID_PREFIX: string = "motion:";

/**
 * Returns the tree node id of a motion.
 *
 * @param name - Name of the motion.
 */
export function toMotionNodeId(name: string): string {
  return `${MOTION_ID_PREFIX}${name}`;
}

/**
 * Returns the motion name a tree node id holds.
 *
 * @param id - Tree node id.
 * @returns Name of the motion, or null for a group.
 */
export function getMotionNodeName(id: string): string | null {
  return id.startsWith(MOTION_ID_PREFIX) ? id.slice(MOTION_ID_PREFIX.length) : null;
}

/**
 * Groups motion names by their first token. A token with a single motion gets no group.
 *
 * @param names - Motion names, in the order the backend listed them.
 * @returns Groups and ungrouped motions, sorted by label; motions in a group keep the listed order.
 */
export function groupMotionNames(names: ReadonlyArray<string>): Array<ITreeNode<string>> {
  const families: Map<string, Array<string>> = new Map();

  for (const name of names) {
    const token: string = name.split(NAME_SEPARATOR)[0] || name;
    const members: Optional<Array<string>> = families.get(token);

    if (members) {
      members.push(name);
    } else {
      families.set(token, [name]);
    }
  }

  const nodes: Array<ITreeNode<string>> = [...families].map(([token, members]: [string, Array<string>]) =>
    members.length > 1
      ? {
          children: members.map(toMotionNode),
          id: `${GROUP_ID_PREFIX}${token}`,
          label: `${token} (${members.length})`,
        }
      : toMotionNode(members[0])
  );

  return nodes.sort((left: ITreeNode<string>, right: ITreeNode<string>) => left.label.localeCompare(right.label));
}

/**
 * Lists the ids of the group nodes, to expand them.
 *
 * @param nodes - Nodes from {@link groupMotionNames}.
 * @returns Ids of the nodes that have children.
 */
export function listMotionGroupIds(nodes: ReadonlyArray<ITreeNode<string>>): Array<string> {
  return nodes.filter((node: ITreeNode<string>) => node.children?.length).map((node: ITreeNode<string>) => node.id);
}

/**
 * Creates the leaf node of a motion, with its name as the label and the payload.
 *
 * @param name - Name of the motion.
 */
function toMotionNode(name: string): ITreeNode<string> {
  return { id: toMotionNodeId(name), label: name, payload: name };
}
