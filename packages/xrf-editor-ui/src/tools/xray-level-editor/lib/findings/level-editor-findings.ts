import {
  ESceneDrawFindingKind,
  ESceneFindingKind,
  ESceneToolKind,
  SceneDrawFinding,
  SceneDrawFindingKind,
  SceneFinding,
  SceneFindingKind,
  SceneObjectId,
  SceneObjectOutline,
  SceneObjectToolOutline,
  SceneSpawnModelDescription,
  SceneToolDescription,
} from "@xrf/ipc/types/xrf-editor-levels";
import { RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";
import { assertExhaustive, Maybe } from "@xrf/types";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { listTextureFindings } from "@/core/level/lib/findings/level-texture-findings";
import { ILevelTextureFinding } from "@/core/level/lib/texture/level-texture-report";
import { findSceneObject } from "@/tools/xray-level-editor/lib/tools/scene-objects";
import { getSceneToolLabel } from "@/tools/xray-level-editor/lib/tools/scene-tools";

/**
 * Rule of a library object the renderer could not build a model from.
 */
export const LEVEL_EDITOR_MODEL_PROBLEM_RULE: string = "Library object not drawn";

/**
 * Rule of a spawn point model that is in the game data but that the renderer could not read.
 */
export const LEVEL_EDITOR_SPAWN_MODEL_PROBLEM_RULE: string = "Spawn point model not drawn";

/**
 * Sources of a scene's problems: the open, the reads of its parts, and the renderer once it is resident.
 */
export interface ILevelEditorFindingSources {
  /** Tools with part files in the scene, for their labels; other tools are labelled by name. */
  tools: ReadonlyArray<SceneToolDescription>;
  /** Findings about the scene's part files, from the open. */
  scene: ReadonlyArray<SceneFinding>;
  /** Object tools whose objects were not read. */
  objects: ReadonlyArray<SceneFinding>;
  /** Binary tools whose parts were not read. */
  binaryTools: ReadonlyArray<SceneFinding>;
  /** Scene objects that are not drawn. */
  drawing: ReadonlyArray<SceneDrawFinding>;
  /** Objects of every object tool, for their names in drawing and model problems. */
  objectTools: ReadonlyArray<SceneObjectToolOutline>;
  /** Textures the renderer could not resolve properly. */
  textures: ReadonlyArray<ILevelTextureFinding>;
  /** Models the renderer could not build: library objects by reference, spawn point models by file. */
  models: ReadonlyArray<RenderLoadFailure>;
  /** Spawn points drawn as models, to name those that use a failed model. */
  spawnModels: ReadonlyArray<SceneSpawnModelDescription>;
}

/**
 * Lists what the SDK's Level Editor would skip or refuse in a scene, and what is not drawn, one row per problem.
 *
 * The order is part files, object tools, binary tools, undrawn scene objects, textures, then models. A part's subject
 * is its tool and file, and a drawing problem's is the object and its library object. A model problem names the first
 * object that uses the model and counts the others.
 */
export function listLevelEditorFindings(sources: ILevelEditorFindingSources): Array<IEditorFinding> {
  const tools: ReadonlyMap<string, SceneToolDescription> = new Map(
    sources.tools.map((tool: SceneToolDescription) => [tool.name, tool])
  );

  const parts: Array<IEditorFinding> = [...sources.scene, ...sources.objects, ...sources.binaryTools].map(
    (finding: SceneFinding): IEditorFinding => {
      const tool: Maybe<SceneToolDescription> = tools.get(finding.tool);
      const label: string = getSceneToolLabel(tool?.kind ?? null, finding.tool);

      return {
        ...(finding.file ? { location: { line: null, path: finding.file } } : {}),
        message: finding.message,
        rule: describeSceneFindingKind(finding.kind),
        subject: finding.file ? `${label} · ${finding.file}` : label,
      };
    }
  );

  const drawing: Array<IEditorFinding> = sources.drawing.map((finding: SceneDrawFinding): IEditorFinding => ({
    message: finding.message,
    rule: describeSceneDrawFindingKind(finding.kind),
    subject: `${nameSceneObject(sources.objectTools, finding.object)} · ${finding.reference}`,
  }));

  return [...parts, ...drawing, ...listTextureFindings(sources.textures), ...listModelFindings(sources)];
}

/**
 * Returns the rule name of a part finding.
 */
export function describeSceneFindingKind(kind: SceneFindingKind): string {
  switch (kind) {
    case ESceneFindingKind.UNREADABLE:
      return "Unreadable";

    case ESceneFindingKind.WRONG_VERSION:
      return "Wrong tool version";

    case ESceneFindingKind.FOREIGN_CLASS:
      return "Another tool's class";

    default:
      return assertExhaustive(kind);
  }
}

/**
 * Returns the rule name of a scene object that is not drawn.
 */
export function describeSceneDrawFindingKind(kind: SceneDrawFindingKind): string {
  switch (kind) {
    case ESceneDrawFindingKind.MISSING:
      return "Library object missing";

    case ESceneDrawFindingKind.UNREADABLE:
      return "Library object unreadable";

    default:
      return assertExhaustive(kind);
  }
}

/**
 * Lists the models the renderer could not build, naming the first object that uses each and counting the rest.
 *
 * Library objects that `drawing` already lists are skipped.
 */
function listModelFindings(sources: ILevelEditorFindingSources): Array<IEditorFinding> {
  const { models, drawing, spawnModels, objectTools } = sources;
  const listed: ReadonlySet<string> = new Set(drawing.map((finding: SceneDrawFinding) => finding.reference));
  const failed: ReadonlyArray<RenderLoadFailure> = models.filter(
    (failure: RenderLoadFailure) => !listed.has(failure.name)
  );

  if (!failed.length) {
    return [];
  }

  const placing: Map<string, Array<string>> = new Map(failed.map((failure: RenderLoadFailure) => [failure.name, []]));
  const standing: Map<string, Array<string>> = new Map();
  const objects: ReadonlyArray<SceneObjectOutline> =
    objectTools.find((tool: SceneObjectToolOutline) => tool.tool === ESceneToolKind.SCENE_OBJECT)?.objects ?? [];

  // For a scene object, `placed` is its library object.
  for (const object of objects) {
    if (object.placed !== null) {
      placing.get(object.placed)?.push(object.name);
    }
  }

  for (const model of spawnModels) {
    standing.set(model.model, [...(standing.get(model.model) ?? []), nameSceneObject(objectTools, model.object)]);
  }

  return failed.map(({ name, reason }: RenderLoadFailure): IEditorFinding => {
    const spawnPoints: Maybe<ReadonlyArray<string>> = standing.get(name);
    const [first, ...rest] = spawnPoints ?? placing.get(name) ?? [];

    if (spawnPoints) {
      return {
        message: `${describePlacing(first, rest.length, "spawn point")} not drawn as a model: ${reason}`,
        rule: LEVEL_EDITOR_SPAWN_MODEL_PROBLEM_RULE,
        subject: first ? `${first} · ${name}` : name,
      };
    }

    return {
      message: `${describePlacing(first, rest.length, "scene object")} not drawn: ${reason}`,
      rule: LEVEL_EDITOR_MODEL_PROBLEM_RULE,
      subject: first ? `${first} · ${name}` : name,
    };
  });
}

/**
 * Returns the subject of a sentence about undrawn objects: `first` and the count of `others`.
 */
function describePlacing(first: Maybe<string>, others: number, noun: string): string {
  if (!first) {
    return `Its ${noun}s are`;
  }

  if (!others) {
    return `${first} is`;
  }

  return `${first} and ${others} more ${noun}${others === 1 ? "" : "s"} are`;
}

/**
 * Returns a scene object's name, or its tool and index when the outline lacks it.
 */
function nameSceneObject(objectTools: ReadonlyArray<SceneObjectToolOutline>, id: SceneObjectId): string {
  return findSceneObject(objectTools, id)?.name ?? `${getSceneToolLabel(id.tool, id.tool)} #${id.index}`;
}
