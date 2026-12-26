import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { IpcCommandMocks } from "@xrf/ipc/testing";
import {
  ESceneBinaryToolDescription,
  ESceneObjectProperties,
  ESceneSpawnKind,
  ESceneToolFormat,
  ESceneToolKind,
  SceneBinaryToolsDescription,
  SceneDrawDescription,
  SceneDrawFinding,
  SceneFinding,
  SceneHelpersDescription,
  SceneObjectDescription,
  SceneObjectId,
  SceneObjectOutline,
  SceneObjectsOutline,
  SceneObjectToolOutline,
  SceneSpawnField,
  SceneToolDescription,
  SceneToolFormat,
  SceneToolKind,
  SelectedSceneDescription,
} from "@xrf/ipc/types/xrf-editor-levels";
import { EXrayEngineChoice } from "@xrf/ipc/types/xrf-engine-target";
import { Nullable } from "@xrf/types";

import { createRoots } from "@/core/assets/lib/roots";
import { mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";

/**
 * GUID of every part of the fixture scene.
 */
export const MOCK_SCENE_GUID: string = "1a2b3c4d:5e6f7a8b";

/**
 * Creates a scene tool with one part file of `size` bytes, named after the tool.
 */
export function mockSceneToolDescription(
  kind: SceneToolKind,
  format: SceneToolFormat = ESceneToolFormat.OBJECT,
  size: number = 2048
): SceneToolDescription {
  return { files: [{ guid: MOCK_SCENE_GUID, name: `${kind}.part`, size }], format, kind, name: kind, size };
}

/**
 * Creates an open scene with scene objects, spawn points and an AI map, without problems.
 */
export function mockSelectedSceneDescription(
  overrides: Partial<SelectedSceneDescription> = {}
): SelectedSceneDescription {
  return {
    buildParams: {
      lightJitterSamples: 9,
      lightPixelPerMeter: 10,
      lightQuality: 2,
      smoothAngle: 75,
      weldDistance: 0.005,
    },
    camera: { position: { x: 1, y: 2, z: -5 }, rotation: { x: 0, y: Math.PI / 2, z: 0 } },
    game: { engine: EXrayEngineChoice.AUTO, isDltx: false, roots: createRoots([]) },
    guid: MOCK_SCENE_GUID,
    name: "labx8",
    objectsRoots: createRoots(["C:\\rawdata\\objects"]),
    findings: [],
    source: { path: "C:\\rawdata\\levels\\labx8.level" },
    tools: [
      mockSceneToolDescription(ESceneToolKind.SCENE_OBJECT),
      mockSceneToolDescription(ESceneToolKind.SPAWN),
      mockSceneToolDescription(ESceneToolKind.AI_MAP, ESceneToolFormat.BINARY, 65_536),
    ],
    ...overrides,
  };
}

/**
 * Creates a scene object that places a library object at the origin.
 */
export function mockSceneObject(overrides: Partial<SceneObjectDescription> = {}): SceneObjectDescription {
  return {
    flags: 0,
    group: null,
    id: { index: 0, tool: ESceneToolKind.SCENE_OBJECT },
    name: "box_1",
    properties: {
      flags: 0,
      isFound: true,
      kind: ESceneObjectProperties.SCENE_OBJECT,
      reference: "props\\box",
    },
    transform: {
      position: { x: 0, y: 0, z: 0 },
      rotation: { x: 0, y: 0, z: 0 },
      scale: { x: 1, y: 1, z: 1 },
    },
    ...overrides,
  };
}

/**
 * Creates a spawn point that places a server entity.
 *
 * @param index - Index within the spawn tool.
 * @param name - Object name.
 * @param section - Config section of the entity.
 * @param data - Saved spawn data fields.
 */
export function mockSceneSpawn(
  index: number,
  name: string,
  section: string,
  data: Array<SceneSpawnField> = []
): SceneObjectDescription {
  return mockSceneObject({
    id: { index, tool: ESceneToolKind.SPAWN },
    name,
    properties: {
      attached: null,
      kind: ESceneObjectProperties.SPAWN,
      spawn: { data, flags: 0, kind: ESceneSpawnKind.ENTITY, section },
    },
  });
}

/**
 * Converts a described object to its outline, as the backend does.
 *
 * The outline's `placed` is a scene object's library object, a particle's effect or a spawned entity's section.
 */
export function toMockSceneObjectOutline(object: SceneObjectDescription): SceneObjectOutline {
  const { properties } = object;
  const placed: Nullable<string> =
    properties.kind === ESceneObjectProperties.SCENE_OBJECT || properties.kind === ESceneObjectProperties.PARTICLE
      ? properties.reference
      : properties.kind === ESceneObjectProperties.SPAWN && properties.spawn.kind === ESceneSpawnKind.ENTITY
        ? properties.spawn.section
        : null;

  return { group: object.group, name: object.name, placed };
}

/**
 * Creates an object tool's outline, with the objects in index order.
 */
export function mockSceneObjectTool(
  tool: SceneToolKind,
  objects: Array<SceneObjectDescription>
): SceneObjectToolOutline {
  objects.forEach((object: SceneObjectDescription, index: number) => {
    if (object.id.tool !== tool || object.id.index !== index) {
      throw new Error(`Object ${object.name} stands at ${tool} ${index}, not at its id`);
    }
  });

  return { objects: objects.map(toMockSceneObjectOutline), tool };
}

/**
 * Creates the fixture scene's object descriptions: two library objects, one of them not found, and three spawn points.
 */
export function mockSceneObjects(): Array<SceneObjectDescription> {
  return [
    mockSceneObject({ id: { index: 0, tool: ESceneToolKind.SCENE_OBJECT }, name: "box_10" }),
    mockSceneObject({
      id: { index: 1, tool: ESceneToolKind.SCENE_OBJECT },
      name: "box_2",
      properties: {
        flags: 0,
        isFound: false,
        kind: ESceneObjectProperties.SCENE_OBJECT,
        reference: "props\\crate",
      },
    }),
    mockSceneSpawn(0, "stalker_1", "stalker"),
    mockSceneSpawn(1, "medkit_1", "medkit"),
    mockSceneSpawn(2, "stalker_2", "stalker"),
  ];
}

/**
 * Groups object outlines by tool, in the order the tools first appear.
 *
 * @param objects - Object descriptions.
 * @param findings - Findings for tools whose objects were not read.
 */
export function toMockSceneObjectsOutline(
  objects: ReadonlyArray<SceneObjectDescription>,
  findings: Array<SceneFinding> = []
): SceneObjectsOutline {
  const tools: Array<SceneToolKind> = [...new Set(objects.map((object: SceneObjectDescription) => object.id.tool))];

  return {
    findings,
    tools: tools.map((tool: SceneToolKind): SceneObjectToolOutline =>
      mockSceneObjectTool(
        tool,
        objects.filter((object: SceneObjectDescription) => object.id.tool === tool)
      )
    ),
  };
}

/**
 * Creates the outline of `mockSceneObjects`.
 *
 * @param findings - Findings for tools whose objects were not read.
 */
export function mockSceneObjectsOutline(findings: Array<SceneFinding> = []): SceneObjectsOutline {
  return toMockSceneObjectsOutline(mockSceneObjects(), findings);
}

/**
 * Creates the fixture scene's binary tools: its AI map.
 *
 * @param findings - Findings for binary tools whose parts were not read.
 */
export function mockSceneBinaryToolsDescription(findings: Array<SceneFinding> = []): SceneBinaryToolsDescription {
  return { findings, tools: [{ nodes: 12_480, tool: ESceneBinaryToolDescription.AI_MAP }] };
}

/**
 * Creates the fixture scene's drawing, whose bounds are ten metres across and off the origin.
 *
 * @param findings - Findings for scene objects that are not drawn.
 */
export function mockSceneDrawDescription(findings: Array<SceneDrawFinding> = []): SceneDrawDescription {
  return {
    bounds: {
      boundingBox: { max: { x: 15, y: 5, z: -15 }, min: { x: 5, y: -5, z: -25 } },
      boundingSphere: { center: { x: 10, y: 0, z: -20 }, radius: 8.66 },
    },
    findings,
  };
}

/**
 * Creates the fixture scene's helpers: the icons of three spawn points, away from the drawn objects.
 */
export function mockSceneHelpersDescription(overrides: Partial<SceneHelpersDescription> = {}): SceneHelpersDescription {
  return {
    bounds: {
      boundingBox: { max: { x: -10, y: 2, z: 4 }, min: { x: -14, y: 0, z: 0 } },
      boundingSphere: { center: { x: -12, y: 1, z: 2 }, radius: 3 },
    },
    spawnModels: [],
    tools: [{ count: 3, tool: ESceneToolKind.SPAWN }],
    ...overrides,
  };
}

/**
 * Helpers response of a scene that draws no helper.
 */
export const MOCK_NO_SCENE_HELPERS: SceneHelpersDescription = { bounds: null, spawnModels: [], tools: [] };

/**
 * Responses for a fixture scene's parts; each defaults to the fixture's own.
 */
export interface IMockSceneParts {
  objects?: SceneObjectsOutline;
  /** Objects that `describe_scene_object` finds by id; `mockSceneObjects` by default. */
  described?: Array<SceneObjectDescription>;
  binaryTools?: SceneBinaryToolsDescription;
  drawing?: SceneDrawDescription;
  helpers?: SceneHelpersDescription;
}

/**
 * Creates responses for the `describe_scene_*` commands, as snapshots of the requested session at `revision`.
 *
 * `describe_scene_object` answers from `described`, or null for an unknown id.
 */
export function mockScenePartResponses(parts: IMockSceneParts = {}, revision: number = 0): IpcCommandMocks {
  return {
    [ELevelsCommand.DESCRIBE_SCENE_OBJECTS]: (args: { sessionId: string }) =>
      mockSessionSnapshot(parts.objects ?? mockSceneObjectsOutline(), args.sessionId, revision),
    [ELevelsCommand.DESCRIBE_SCENE_OBJECT]: (args: { sessionId: string; id: SceneObjectId }) =>
      mockSessionSnapshot(
        (parts.described ?? mockSceneObjects()).find(
          (object: SceneObjectDescription) => object.id.tool === args.id.tool && object.id.index === args.id.index
        ) ?? null,
        args.sessionId,
        revision
      ),
    [ELevelsCommand.DESCRIBE_SCENE_BINARY_TOOLS]: (args: { sessionId: string }) =>
      mockSessionSnapshot(parts.binaryTools ?? mockSceneBinaryToolsDescription(), args.sessionId, revision),
    [ELevelsCommand.DESCRIBE_SCENE_DRAW]: (args: { sessionId: string }) =>
      mockSessionSnapshot(parts.drawing ?? mockSceneDrawDescription(), args.sessionId, revision),
    [ELevelsCommand.DESCRIBE_SCENE_HELPERS]: (args: { sessionId: string }) =>
      mockSessionSnapshot(parts.helpers ?? mockSceneHelpersDescription(), args.sessionId, revision),
  };
}
