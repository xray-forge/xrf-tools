import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { IpcCommandMocks } from "@xrf/ipc/testing";
import { EClsId } from "@xrf/ipc/types/xray-spawn";
import { EXrayEngine, EXrayEngineEvidence } from "@xrf/ipc/types/xrf-engine-target";
import {
  ELevelObjectId,
  ELevelObjectKind,
  ELevelObjectShape,
  ELevelRestriction,
  LevelObject,
  LevelObjectId,
  LevelObjectSpawn,
} from "@xrf/ipc/types/xrf-level-presentation";
import {
  LevelMapDescription,
  LevelStart,
  LevelTextureReference,
  SelectedLevelDescription,
} from "@xrf/ipc/types/xrf-level-source";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { ERenderTextureGroup } from "@xrf/ipc/types/xrf-renderer-contract";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { SectorOutline } from "@xrf/ipc/types/xrf-visual";
import { Nullable } from "@xrf/types";

import { createRoots } from "@/core/assets/lib/roots";
import { ILevelFeatureOptions } from "@/core/level/lib/features/level-feature-options";
import { ETextureResidency } from "@/core/level/lib/surface/level-surface-texture";
import { ILevelTextureReport } from "@/core/level/lib/texture/level-texture-report";
import { mockVisualBounds, mockVisualTransform } from "@/core/visuals/fixtures/visual.mocks";
import { mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";

/**
 * Creates the outline of one sector whose geometry is not read yet.
 *
 * @param overrides - Fields to replace.
 * @returns An outline with one drawable.
 */
export function mockSectorOutline(overrides: Partial<SectorOutline> = {}): SectorOutline {
  return {
    bounds: mockVisualBounds(),
    drawables: 1,
    root: 0,
    sector: 0,
    ...overrides,
  };
}

/**
 * Creates a texture reference of a level's shader table.
 *
 * @param name - Reference as the table spells it.
 * @param isPresent - Whether the texture roots hold it.
 * @returns The reference.
 */
export function mockLevelTextureReference(name: string, isPresent: boolean = true): LevelTextureReference {
  // A single `\` would escape the interpolation in the template literal.
  return { logicalPath: isPresent ? `textures\\${name}.dds` : null, reference: name };
}

/**
 * Creates a spawned level object: a crate at the origin with the first spawn index and the first visual.
 *
 * @param overrides - Fields to replace on the object.
 * @param spawn - Fields to replace on its spawn record.
 * @returns The object.
 */
export function mockLevelObject(
  overrides: Partial<LevelObject> = {},
  spawn: Partial<LevelObjectSpawn> = {}
): LevelObject {
  return {
    id: { index: 0, source: ELevelObjectId.SPAWN },
    kind: ELevelObjectKind.PROPS,
    light: null,
    name: "crate",
    parent: null,
    patrol: null,
    patrolPoint: null,
    placement: null,
    spawn: {
      clsid: EClsId.O_PHYS_S,
      release: null,
      section: "physic_object",
      storyId: null,
      visual: 0,
      ...spawn,
    },
    transform: mockVisualTransform({ x: 0, y: 0, z: 0 }),
    volume: null,
    ...overrides,
  };
}

/**
 * Creates a patrol path whose points stand a metre apart along `x`, each linked to the next.
 *
 * @param path - Index among the level's patrols.
 * @param name - Path name.
 * @param points - Number of points, named from `wp00`.
 * @returns The path, then its points.
 */
export function mockLevelPatrol(path: number, name: string, points: number): Array<LevelObject> {
  const id: LevelObjectId = { path, source: ELevelObjectId.PATROL };

  return [
    mockLevelObject({
      id,
      kind: ELevelObjectKind.PATROLS,
      name,
      patrol: {
        links: Array.from({ length: points - 1 }, (_, from: number) => ({ from, to: from + 1, weight: 1 })),
        points: Array.from({ length: points }, (_, index: number) => ({ x: index, y: 0, z: 0 })),
      },
      spawn: null,
    }),
    ...Array.from({ length: points }, (_, point: number) =>
      mockLevelObject({
        id: { path, point, source: ELevelObjectId.PATROL_POINT },
        kind: ELevelObjectKind.PATROLS,
        name: `wp${String(point).padStart(2, "0")}`,
        parent: id,
        patrolPoint: { flags: point, gameVertex: 1, levelVertex: 100 + point },
        spawn: null,
        transform: mockVisualTransform({ x: point, y: 0, z: 0 }),
      })
    ),
  ];
}

/**
 * Creates a space restrictor of no restriction type, shaped as a sphere around its position.
 *
 * @param index - Index among the spawn's objects.
 * @param radius - Sphere radius in metres.
 * @returns An object without a visual.
 */
export function mockLevelVolumeObject(index: number, radius: number = 2): LevelObject {
  return mockLevelObject(
    {
      id: { index, source: ELevelObjectId.SPAWN },
      kind: ELevelObjectKind.RESTRICTORS,
      name: `restrictor_${index}`,
      volume: {
        destination: null,
        restriction: ELevelRestriction.NONE,
        shapes: [{ center: { x: 0, y: 0, z: 0 }, kind: ELevelObjectShape.SPHERE, radius }],
      },
    },
    { clsid: EClsId.SPC_RS_S, section: "space_restrictor", visual: null }
  );
}

/**
 * Creates a level description as `open_level` returns it.
 *
 * @param overrides - Fields to replace.
 * @returns A description with one sector.
 */
export function mockSelectedLevelDescription(
  overrides: Partial<SelectedLevelDescription> = {}
): SelectedLevelDescription {
  return {
    bounds: mockVisualBounds(),
    drawables: 1,
    engine: { engine: EXrayEngine.VANILLA, evidence: EXrayEngineEvidence.NAMED, subject: null },
    sun: null,
    lights: 2,
    portals: 0,
    roots: createRoots([]),
    sectors: [mockSectorOutline()],
    shaderEntries: 4,
    source: { kind: "directory", path: "C:\\levels\\zaton" },
    visuals: 2,
    xrlcQuality: 1,
    xrlcVersion: 14,
    ...overrides,
  };
}

/**
 * Parts of an open level that a fixture answers; missing ones answer as empty.
 */
export interface IMockLevelParts {
  levelMap?: Nullable<LevelMapDescription>;
  start?: Nullable<LevelStart>;
  surfaces?: Array<XraySurfaceDescriptor>;
  textures?: Array<LevelTextureReference>;
}

/**
 * Creates mock responses for the queries of a level's parts.
 *
 * @param parts - Parts to answer with.
 * @returns Responses of the `describe_*` queries, each a snapshot of the requested session.
 */
export function mockLevelPartResponses(parts: IMockLevelParts = {}): IpcCommandMocks {
  return {
    [ELevelsCommand.DESCRIBE_LEVEL_MAP]: mockLevelPartAnswer(parts.levelMap ?? null),
    [ELevelsCommand.DESCRIBE_START]: mockLevelPartAnswer(parts.start ?? null),
    [ELevelsCommand.DESCRIBE_SURFACES]: mockLevelPartAnswer(parts.surfaces ?? []),
    [ELevelsCommand.DESCRIBE_TEXTURES]: mockLevelPartAnswer(parts.textures ?? []),
  };
}

/**
 * Creates a mock part query.
 *
 * @param value - Part to answer, or null.
 * @param revision - Revision of the snapshot.
 * @returns A query that answers with a snapshot of the requested session.
 */
export function mockLevelPartAnswer<T>(
  value: T,
  revision: number = 0
): (args: { sessionId: string }) => SessionSnapshot<T> {
  return (args: { sessionId: string }) => mockSessionSnapshot(value, args.sessionId, revision);
}

/**
 * Outcome of one texture reference in a report fixture.
 */
export interface IMockLevelTexture {
  reason: Nullable<string>;
  upload: Nullable<string>;
}

/**
 * Creates a level texture report as the renderer service publishes it.
 *
 * @param entries - Outcome of each reference.
 * @returns The report.
 */
export function mockLevelTextureReport(entries: Record<string, IMockLevelTexture> = {}): ILevelTextureReport {
  return {
    residency: new Map(
      Object.entries(entries).map(([reference, loaded]) => [
        reference,
        {
          reason: loaded.reason,
          reference,
          state: loaded.reason ? ETextureResidency.FALLBACK : ETextureResidency.RESIDENT,
          upload: loaded.upload,
        },
      ])
    ),
    findings: Object.entries(entries)
      .filter(([, loaded]) => loaded.reason)
      .map(([reference, loaded]) => ({
        group: ERenderTextureGroup.SURFACES,
        reason: loaded.reason as string,
        reference,
      })),
    notResident: 0,
    uploaded: Object.keys(entries).length,
  };
}

/**
 * Creates the feature overrides of a level view, none by default.
 *
 * @param overrides - Groups the view sets.
 * @returns The feature options.
 */
export function mockLevelFeatureOptions(overrides: Partial<ILevelFeatureOptions> = {}): ILevelFeatureOptions {
  return {
    ambientOcclusion: {},
    antialiasing: null,
    colorSpace: null,
    displayTransform: null,
    lightLevel: null,
    sunTint: null,
    upscaling: {},
    output: {},
    camera: {},
    debanding: {},
    mipChainBloom: {},
    fog: {},
    glass: {},
    grading: {},
    grass: {},
    indirectLight: {},
    lights: {},
    parallax: {},
    rain: {},
    reflections: {},
    shadows: {},
    terrain: {},
    volumetric: {},
    water: {},
    ...overrides,
  };
}
