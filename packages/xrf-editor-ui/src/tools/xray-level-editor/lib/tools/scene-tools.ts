import { formatCount } from "@xrf/format";
import {
  ESceneBinaryToolDescription,
  ESceneToolKind,
  SceneBinaryToolDescription,
  SceneToolKind,
} from "@xrf/ipc/types/xrf-editor-levels";
import { assertExhaustive, Maybe, Nullable } from "@xrf/types";

/**
 * Panel label of each tool of the SDK's Level Editor.
 */
export const SCENE_TOOL_LABELS: Readonly<Record<ESceneToolKind, string>> = {
  [ESceneToolKind.GROUP]: "Groups",
  [ESceneToolKind.GLOW]: "Glows",
  [ESceneToolKind.SCENE_OBJECT]: "Scene objects",
  [ESceneToolKind.LIGHT]: "Lights",
  [ESceneToolKind.SHAPE]: "Shapes",
  [ESceneToolKind.SOUND_SOURCE]: "Sound sources",
  [ESceneToolKind.SPAWN]: "Spawn points",
  [ESceneToolKind.WAY]: "Ways",
  [ESceneToolKind.SECTOR]: "Sectors",
  [ESceneToolKind.PORTAL]: "Portals",
  [ESceneToolKind.SOUND_ENVIRONMENT]: "Sound environments",
  [ESceneToolKind.PARTICLE]: "Particles",
  [ESceneToolKind.DETAIL_OBJECT]: "Detail objects",
  [ESceneToolKind.AI_MAP]: "AI map",
  [ESceneToolKind.WALLMARK]: "Wallmarks",
  [ESceneToolKind.FOG_VOLUME]: "Fog volumes",
};

/**
 * Returns a tool's panel label, or its name when the tool is unknown.
 *
 * Without a kind, the name is matched, since a kind's IPC value is its part-file name.
 */
export function getSceneToolLabel(kind: Nullable<SceneToolKind>, name: string): string {
  const known: Maybe<SceneToolKind> = kind ?? Object.values(ESceneToolKind).find((it: ESceneToolKind) => it === name);

  return known === undefined ? name : SCENE_TOOL_LABELS[known];
}

/**
 * Describes a binary tool's counts for its Outliner row.
 */
export function describeSceneBinaryTool(tool: SceneBinaryToolDescription): string {
  switch (tool.tool) {
    case ESceneBinaryToolDescription.AI_MAP:
      return `${formatCount(tool.nodes)} nodes`;

    case ESceneBinaryToolDescription.DETAIL_OBJECT:
      return `${formatCount(tool.objects)} objects · ${formatCount(tool.slots)} slots`;

    case ESceneBinaryToolDescription.WALLMARK:
      return `${formatCount(tool.marks)} marks · ${formatCount(tool.slots)} slots`;

    default:
      return assertExhaustive(tool);
  }
}
