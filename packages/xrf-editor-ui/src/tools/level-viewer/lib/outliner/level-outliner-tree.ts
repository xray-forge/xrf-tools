import {
  ELevelObjectGroup,
  LevelObject,
  LevelObjectKind,
  LevelObjectKindEntry,
  LevelObjectsDescription,
} from "@xrf/ipc/types/xrf-level-presentation";
import { Nullable } from "@xrf/types";
import { ITreeNode } from "@xrf/ui/tree";

import {
  ILevelObjectGroupEntry,
  LEVEL_OBJECT_GROUPS,
  listLevelObjectGroupKinds,
  toLevelObjectKey,
} from "@/core/level/lib/objects/level-object-kinds";

/**
 * Number of objects in a group row, and how many of them a new game releases.
 */
interface ILevelOutlinerCount {
  count: number;
  released: number;
}

/**
 * Row of the Outliner: a group of kinds, a kind, a section of a spawned kind, or one object.
 */
export type TLevelOutlinerRow =
  | ({ kind: "group"; entry: ILevelObjectGroupEntry; kinds: ReadonlyArray<LevelObjectKindEntry> } & ILevelOutlinerCount)
  | ({ kind: "kind"; entry: LevelObjectKindEntry } & ILevelOutlinerCount)
  | ({ kind: "section"; section: string } & ILevelOutlinerCount)
  | { kind: "object"; object: LevelObject };

/**
 * Filter of the Outliner's objects.
 */
export interface ILevelOutlinerFilter {
  /** Text to find in a name, section or visual, ignoring case; empty matches everything. */
  text: string;
  /** Kinds to keep; empty keeps every kind. */
  kinds: ReadonlySet<LevelObjectKind>;
}

/**
 * Name order that compares numbers by value: `box_2` before `box_10`.
 */
const NAME_ORDER: Intl.Collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/**
 * Returns the row id of a kind.
 */
export function toLevelOutlinerKindId(kind: LevelObjectKind): string {
  return `kind:${kind}`;
}

/**
 * Returns the row id of a section within a spawned kind.
 */
export function toLevelOutlinerSectionId(kind: LevelObjectKind, section: string): string {
  return `section:${kind}:${section}`;
}

/**
 * Returns the row id of a level object.
 */
export function toLevelOutlinerObjectId(object: LevelObject): string {
  return `object:${toLevelObjectKey(object.id)}`;
}

/**
 * Lists the ids of the rows above an object, from its group down, which must be open to show it.
 */
export function listLevelOutlinerParentIds(object: LevelObject): Array<string> {
  const group: Nullable<ILevelObjectGroupEntry> =
    LEVEL_OBJECT_GROUPS.find((entry: ILevelObjectGroupEntry) =>
      listLevelObjectGroupKinds(entry.group).some((kind: LevelObjectKindEntry) => kind.kind === object.kind)
    ) ?? null;
  const ids: Array<string> = group ? [`group:${group.group}`, toLevelOutlinerKindId(object.kind)] : [];

  if (object.parent) {
    return [...ids, `object:${toLevelObjectKey(object.parent)}`];
  }

  return object.spawn && group?.group === ELevelObjectGroup.SPAWNED
    ? [...ids, toLevelOutlinerSectionId(object.kind, object.spawn.section)]
    : ids;
}

/**
 * Builds the Outliner's tree, `group -> kind -> object`.
 *
 * Objects of a spawned kind are grouped by section, and an object's parts, such as the points of a patrol path, are
 * listed under it. A matching part keeps its parent, and groups without objects are left out.
 *
 * @param description - Objects of the level and the visuals they are drawn as.
 * @param filter - Objects to keep.
 * @returns Groups and kinds in the order of the kind table, sections and objects by name, parts in their parent's
 *   order.
 */
export function toLevelOutlinerTree(
  description: LevelObjectsDescription,
  filter: ILevelOutlinerFilter
): Array<ITreeNode<TLevelOutlinerRow>> {
  const needle: string = filter.text.trim().toLowerCase();

  function isKept(object: LevelObject): boolean {
    return (
      (!filter.kinds.size || filter.kinds.has(object.kind)) &&
      (!needle ||
        [object.name, object.spawn?.section ?? "", toVisual(description, object)].some((text: string) =>
          text.toLowerCase().includes(needle)
        ))
    );
  }

  const keys: Set<string> = new Set(
    description.objects
      .filter(isKept)
      .flatMap((object: LevelObject) => [
        toLevelObjectKey(object.id),
        ...(object.parent ? [toLevelObjectKey(object.parent)] : []),
      ])
  );
  const matched: Array<LevelObject> = description.objects.filter((object: LevelObject) =>
    keys.has(toLevelObjectKey(object.id))
  );

  return LEVEL_OBJECT_GROUPS.flatMap((group: ILevelObjectGroupEntry): Array<ITreeNode<TLevelOutlinerRow>> => {
    const kinds: Array<LevelObjectKindEntry> = listLevelObjectGroupKinds(group.group);
    const children: Array<ITreeNode<TLevelOutlinerRow>> = kinds.flatMap(
      (entry: LevelObjectKindEntry): Array<ITreeNode<TLevelOutlinerRow>> => {
        const objects: Array<LevelObject> = matched.filter((it: LevelObject) => it.kind === entry.kind);

        return objects.length
          ? [
              {
                children:
                  group.group === ELevelObjectGroup.SPAWNED
                    ? toSectionNodes(entry.kind, objects)
                    : toObjectNodes(objects),
                id: toLevelOutlinerKindId(entry.kind),
                label: entry.label,
                payload: { entry, kind: "kind", ...countObjects(objects) },
              },
            ]
          : [];
      }
    );
    const objects: Array<LevelObject> = matched.filter((it: LevelObject) =>
      kinds.some((entry: LevelObjectKindEntry) => entry.kind === it.kind)
    );

    return children.length
      ? [
          {
            children,
            id: `group:${group.group}`,
            label: group.label,
            payload: { entry: group, kind: "group", kinds, ...countObjects(objects) },
          },
        ]
      : [];
  });
}

/**
 * Lists the ids of all rows with children, which are opened to show the matches of a filter.
 */
export function listLevelOutlinerGroupIds(nodes: ReadonlyArray<ITreeNode<TLevelOutlinerRow>>): Array<string> {
  return nodes.flatMap((node: ITreeNode<TLevelOutlinerRow>): Array<string> =>
    node.children?.length ? [node.id, ...listLevelOutlinerGroupIds(node.children)] : []
  );
}

/**
 * Lists the objects in tree order, with parts after their parent, which range selection uses.
 */
export function listLevelOutlinerObjects(nodes: ReadonlyArray<ITreeNode<TLevelOutlinerRow>>): Array<LevelObject> {
  return nodes.flatMap((node: ITreeNode<TLevelOutlinerRow>): Array<LevelObject> => [
    ...(node.payload?.kind === "object" ? [node.payload.object] : []),
    ...listLevelOutlinerObjects(node.children ?? []),
  ]);
}

/**
 * Returns the visual an object is drawn as, or an empty string without one.
 */
function toVisual(description: LevelObjectsDescription, object: LevelObject): string {
  const visual: Nullable<number> = object.spawn?.visual ?? null;

  return visual === null ? "" : (description.visuals[visual] ?? "");
}

/**
 * Builds the rows of objects by name, each with its parts in their own order.
 */
function toObjectNodes(objects: ReadonlyArray<LevelObject>): Array<ITreeNode<TLevelOutlinerRow>> {
  const parts: Map<string, Array<LevelObject>> = new Map();

  for (const object of objects) {
    if (object.parent) {
      const key: string = toLevelObjectKey(object.parent);

      parts.set(key, [...(parts.get(key) ?? []), object]);
    }
  }

  function toNode(object: LevelObject): ITreeNode<TLevelOutlinerRow> {
    const children: Array<ITreeNode<TLevelOutlinerRow>> = (parts.get(toLevelObjectKey(object.id)) ?? []).map(toNode);

    return {
      ...(children.length ? { children } : {}),
      id: toLevelOutlinerObjectId(object),
      label: object.name,
      payload: { kind: "object" as const, object },
    };
  }

  return objects
    .filter((object: LevelObject) => !object.parent)
    .sort((first: LevelObject, second: LevelObject) => NAME_ORDER.compare(first.name, second.name))
    .map(toNode);
}

/**
 * Builds the section rows of a spawned kind, each with its objects by name.
 */
function toSectionNodes(
  kind: LevelObjectKind,
  objects: ReadonlyArray<LevelObject>
): Array<ITreeNode<TLevelOutlinerRow>> {
  const sections: Map<string, Array<LevelObject>> = new Map();

  for (const object of objects) {
    const section: string = object.spawn?.section ?? "";
    const group: Array<LevelObject> = sections.get(section) ?? [];

    group.push(object);
    sections.set(section, group);
  }

  return Array.from(sections.entries())
    .sort(([first], [second]) => NAME_ORDER.compare(first, second))
    .map(([section, members]: [string, Array<LevelObject>]) => ({
      children: toObjectNodes(members),
      id: toLevelOutlinerSectionId(kind, section),
      label: section,
      payload: { kind: "section" as const, section, ...countObjects(members) },
    }));
}

/**
 * Counts objects without their parts, and how many of them a new game releases.
 */
function countObjects(objects: ReadonlyArray<LevelObject>): ILevelOutlinerCount {
  const whole: Array<LevelObject> = objects.filter((object: LevelObject) => !object.parent);

  return {
    count: whole.length,
    released: whole.filter((object: LevelObject) => Boolean(object.spawn?.release)).length,
  };
}
