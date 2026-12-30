import { formatCount } from "@xrf/format";
import {
  SceneBinaryToolDescription,
  SceneBinaryToolsDescription,
  SceneFinding,
  SceneObjectId,
  SceneObjectOutline,
  SceneObjectsOutline,
  SceneObjectToolOutline,
  SceneToolDescription,
  SceneToolKind,
} from "@xrf/ipc/types/xrf-editor-levels";
import { Maybe, Nullable } from "@xrf/types";
import { ITreeNode } from "@xrf/ui/tree";

import { describeSceneBinaryTool, getSceneToolLabel } from "@/tools/xray-level-editor/lib/tools/scene-tools";

/**
 * Kind of an Outliner row.
 */
export enum ELevelEditorOutlinerRow {
  /** Tool of the scene: an object tool with its objects, or a binary tool with its counts. */
  TOOL = "tool",
  /** Object of an object tool. */
  OBJECT = "object",
}

/**
 * Outliner row of a scene object.
 */
export interface ILevelEditorOutlinerObjectRow {
  kind: ELevelEditorOutlinerRow.OBJECT;
  id: SceneObjectId;
  object: SceneObjectOutline;
}

/**
 * Outliner row of the level editor.
 */
export type TLevelEditorOutlinerRow =
  | {
      kind: ELevelEditorOutlinerRow.TOOL;
      /** Tool name, as in its part files. */
      tool: string;
      /** Object count or binary tool counts shown beside the label, or null before they are read. */
      caption: Nullable<string>;
      /** Number of scene problems on the tool. */
      findings: number;
    }
  | ILevelEditorOutlinerObjectRow;

/**
 * Data the Outliner is built from.
 */
export interface ILevelEditorOutlinerSources {
  /** Tools with part files in the scene, in the backend's order. */
  tools: ReadonlyArray<SceneToolDescription>;
  /** Outline of the object tools, or null before it is read. */
  objects: Nullable<SceneObjectsOutline>;
  /** Counts of the binary tools, or null before they are read. */
  binaryTools: Nullable<SceneBinaryToolsDescription>;
  /** Problems found in the scene, each with its tool. */
  findings: ReadonlyArray<SceneFinding>;
}

/**
 * Filter of the Outliner's objects.
 */
export interface ILevelEditorOutlinerFilter {
  /** Text to find in an object's name, reference or section, ignoring case; empty keeps every object. */
  text: string;
}

/**
 * Name order that compares numbers by value, so `box_2` comes before `box_10`.
 */
const NAME_ORDER: Intl.Collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/**
 * Returns the row id of a tool, by its name.
 */
export function toLevelEditorOutlinerToolId(tool: string): string {
  return `tool:${tool}`;
}

/**
 * Returns the row id of a scene object.
 */
export function toLevelEditorOutlinerObjectId(id: SceneObjectId): string {
  return `object:${id.tool}:${id.index}`;
}

/**
 * Builds the scene's `tool -> object` tree, with tools in the backend's order and objects by name.
 *
 * Binary tools are leaves with their counts. Tools without part files follow when objects, such as a group's members,
 * or problems name them. A filter keeps only matching objects and the tools that hold them.
 */
export function toLevelEditorOutlinerTree(
  sources: ILevelEditorOutlinerSources,
  filter: ILevelEditorOutlinerFilter
): Array<ITreeNode<TLevelEditorOutlinerRow>> {
  const needle: string = filter.text.trim().toLowerCase();
  const objectTools: ReadonlyMap<string, SceneObjectToolOutline> = new Map(
    (sources.objects?.tools ?? []).map((it: SceneObjectToolOutline) => [it.tool, it])
  );
  const binaryTools: ReadonlyMap<string, SceneBinaryToolDescription> = new Map(
    (sources.binaryTools?.tools ?? []).map((it: SceneBinaryToolDescription) => [it.tool, it])
  );
  const findings: Map<string, number> = new Map();

  for (const finding of sources.findings) {
    findings.set(finding.tool, (findings.get(finding.tool) ?? 0) + 1);
  }

  // Every source names its tools the same way.
  const tools: Map<string, Nullable<SceneToolKind>> = new Map(
    sources.tools.map((it: SceneToolDescription) => [it.name, it.kind])
  );

  for (const tool of [...objectTools.values(), ...binaryTools.values()]) {
    if (!tools.has(tool.tool)) {
      tools.set(tool.tool, tool.tool);
    }
  }

  for (const tool of findings.keys()) {
    if (!tools.has(tool)) {
      tools.set(tool, null);
    }
  }

  return Array.from(tools).flatMap(
    ([tool, kind]: [string, Nullable<SceneToolKind>]): Array<ITreeNode<TLevelEditorOutlinerRow>> => {
      const objects: Maybe<SceneObjectToolOutline> = objectTools.get(tool);
      const binary: Maybe<SceneBinaryToolDescription> = binaryTools.get(tool);
      const kept: Array<ILevelEditorOutlinerObjectRow> = objects
        ? toObjectRows(objects).filter((row: ILevelEditorOutlinerObjectRow) => !needle || isMatched(row.object, needle))
        : [];

      if (needle && !kept.length) {
        return [];
      }

      return [
        {
          ...(kept.length ? { children: toObjectNodes(kept) } : {}),
          id: toLevelEditorOutlinerToolId(tool),
          label: getSceneToolLabel(kind, tool),
          payload: {
            caption: objects ? formatCount(kept.length) : binary ? describeSceneBinaryTool(binary) : null,
            kind: ELevelEditorOutlinerRow.TOOL,
            findings: findings.get(tool) ?? 0,
            tool,
          },
        },
      ];
    }
  );
}

/**
 * Lists the ids of rows with children, which a filter opens to show its matches.
 */
export function listLevelEditorOutlinerParentIds(
  nodes: ReadonlyArray<ITreeNode<TLevelEditorOutlinerRow>>
): Array<string> {
  return nodes.flatMap((node: ITreeNode<TLevelEditorOutlinerRow>) => (node.children?.length ? [node.id] : []));
}

/**
 * Counts the objects in an Outliner tree.
 */
export function countLevelEditorOutlinerObjects(nodes: ReadonlyArray<ITreeNode<TLevelEditorOutlinerRow>>): number {
  return nodes.reduce((sum: number, node: ITreeNode<TLevelEditorOutlinerRow>) => sum + (node.children?.length ?? 0), 0);
}

/**
 * Creates the rows of a tool's objects, whose index is the place in the tool's outline.
 */
function toObjectRows(tool: SceneObjectToolOutline): Array<ILevelEditorOutlinerObjectRow> {
  return tool.objects.map((object: SceneObjectOutline, index: number): ILevelEditorOutlinerObjectRow => ({
    id: { index, tool: tool.tool },
    kind: ELevelEditorOutlinerRow.OBJECT,
    object,
  }));
}

/**
 * Converts object rows to tree nodes, sorted by name.
 */
function toObjectNodes(rows: ReadonlyArray<ILevelEditorOutlinerObjectRow>): Array<ITreeNode<TLevelEditorOutlinerRow>> {
  return [...rows]
    .sort((first: ILevelEditorOutlinerObjectRow, second: ILevelEditorOutlinerObjectRow) =>
      NAME_ORDER.compare(first.object.name, second.object.name)
    )
    .map((row: ILevelEditorOutlinerObjectRow): ITreeNode<TLevelEditorOutlinerRow> => ({
      id: toLevelEditorOutlinerObjectId(row.id),
      label: row.object.name,
      payload: row,
    }));
}

/**
 * Returns whether an object's name, or the library object, effect or section it places, contains `needle`.
 */
function isMatched(object: SceneObjectOutline, needle: string): boolean {
  return [object.name, object.placed ?? ""].some((text: string) => text.toLowerCase().includes(needle));
}
