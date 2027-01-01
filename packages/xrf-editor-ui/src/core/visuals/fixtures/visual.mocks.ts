import { EObjectInference } from "@xrf/ipc/types/xray-object-rawdata";
import { AssetTextureDescriptor, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { SelectedObjectDescription, SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";
import { XrayMaterialDescriptor, XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { Vector3d } from "@xrf/ipc/types/xrf-math";
import {
  VisualBone,
  VisualBounds,
  VisualDescription,
  VisualGeometry,
  VisualMotionBake,
  VisualSubmesh,
  VisualTextureDependency,
  VisualTransform,
} from "@xrf/ipc/types/xrf-visual";

import { createRoots } from "@/core/assets/lib/roots";
import { mockHeldSessionRoot } from "@/core/session/fixtures/session-root.mocks";
import { MOTION_DEFAULT_SPEED, MOTION_SAMPLE_FPS } from "@/core/visuals/lib/visual-motion";
import { IVisualModelViews } from "@/core/visuals/lib/visual-views";
import { VisualLoadService } from "@/core/visuals/services/visual-load";

/**
 * Creates a visual bounds fixture.
 *
 * @param overrides - Field values to override.
 * @returns Visual bounds fixture.
 */
export function mockVisualBounds(overrides: Partial<VisualBounds> = {}): VisualBounds {
  return {
    boundingBox: { min: { x: -1, y: -1, z: -1 }, max: { x: 1, y: 1, z: 1 } },
    boundingSphere: { center: { x: 0, y: 0, z: 0 }, radius: 1.5 },
    ...overrides,
  };
}

/**
 * Creates a packed submesh fixture of one triangle.
 *
 * @param overrides - Submesh field values to override.
 * @param geometryOverrides - Geometry field values to override, such as the draw range.
 * @returns Submesh fixture.
 */
export function mockPackedSubmesh(
  overrides: Partial<Omit<VisualSubmesh, "content">> = {},
  geometryOverrides: Partial<VisualGeometry> = {}
): VisualSubmesh {
  return {
    index: 0,
    modelType: 5,
    modelTypeLabel: "MT_SKELETON_GEOMDEF_ST",
    textureName: "wpn\\wpn_ak74",
    shaderName: "models\\weapons",
    ...overrides,
    content: {
      kind: "packed",
      geometry: {
        vertexCount: 3,
        indexCount: 3,
        isSkinned: false,
        detailLevels: [{ start: 0, count: 3 }],
        bounds: mockVisualBounds(),
        ...geometryOverrides,
      },
    },
  };
}

/**
 * Creates a skipped submesh fixture, which has nothing to draw.
 *
 * @param overrides - Field values to override.
 * @returns Submesh with the reason it has no geometry.
 */
export function mockSkippedSubmesh(overrides: Partial<Omit<VisualSubmesh, "content">> = {}): VisualSubmesh {
  return {
    index: 1,
    modelType: 5,
    modelTypeLabel: "MT_SKELETON_GEOMDEF_ST",
    textureName: null,
    shaderName: null,
    ...overrides,
    content: { kind: "skipped", cause: "unsupported", reason: "Carries no geometry chunk" },
  };
}

/**
 * Creates a visual description fixture.
 *
 * @param overrides - Field values to override.
 * @returns Visual description fixture.
 */
export function mockVisualDescription(overrides: Partial<VisualDescription> = {}): VisualDescription {
  return {
    version: 4,
    modelType: 3,
    modelTypeLabel: "MT_SKELETON_ANIM",
    shaderId: 0,
    sourceFile: "x:\\rawdata\\objects\\wpn_ak74.object",
    declaredBounds: mockVisualBounds(),
    computedBounds: mockVisualBounds(),
    submeshes: [],
    bones: [],
    motionRefs: [],
    embeddedMotions: [],
    ...overrides,
  };
}

/**
 * Creates an unrotated transform.
 *
 * @param translation - Position of the transform's origin.
 * @returns Transform fixture with an identity basis.
 */
export function mockVisualTransform(translation: Vector3d): VisualTransform {
  return {
    i: { x: 1, y: 0, z: 0 },
    j: { x: 0, y: 1, z: 0 },
    k: { x: 0, y: 0, z: 1 },
    c: translation,
  };
}

/**
 * Creates a bone fixture, which has a bind pose only when given a transform.
 *
 * @param overrides - Field values to override.
 * @returns Bone fixture.
 */
export function mockVisualBone(overrides: Partial<VisualBone> = {}): VisualBone {
  return {
    name: "bip01",
    parent: "",
    parentIndex: null,
    bindTransform: null,
    ...overrides,
  };
}

/**
 * Creates a selected visual fixture: a description with its source.
 *
 * @param overrides - Field values to override.
 * @returns Selected visual fixture.
 */
export function mockSelectedVisual(overrides: Partial<SelectedVisualDescription> = {}): SelectedVisualDescription {
  return {
    source: { kind: EAssetSource.FILE, path: "C:\\gamedata\\meshes\\wpn_ak74.ogf" },
    description: mockVisualDescription(),
    dependencies: { motions: [], textures: [] },
    roots: createRoots([]),
    textures: {},
    materials: {},
    surfaces: [],
    texturesLtx: null,
    object: null,
    ...overrides,
  };
}

/**
 * Creates the description of an SDK object with one surface, one bone and the provenance of a decompile.
 */
export function mockSelectedObject(overrides: Partial<SelectedObjectDescription> = {}): SelectedObjectDescription {
  return {
    surfaces: [
      {
        name: "crate",
        texture: "wood\\wood_plank6",
        shader: "models\\model",
        compilerShader: "default",
        gameMaterial: "default",
        isTwoSided: false,
        faceCount: 12,
      },
    ],
    bones: [{ name: "link", parent: "", gameMaterial: "objects\\wood", shape: "Box", joint: "Rigid", mass: 10 }],
    meshCount: 1,
    pointCount: 8,
    faceCount: 12,
    smoothingGroupCount: 1,
    motionReferences: [],
    hasEmbeddedMotions: false,
    classScript: null,
    lods: null,
    provenance: {
      inferred: [EObjectInference.SURFACE_COMPILER_SHADERS, EObjectInference.SURFACE_GAME_MATERIALS],
    },
    ...overrides,
  };
}

/**
 * Puts a visual on a loader at once, as a restore would, for a test that cannot wait for one.
 *
 * @param loadService - Loader that receives the visual.
 * @param selected - Visual to hold.
 * @param sessionId - Session id of the visual.
 */
export function mockLoadedVisual(
  loadService: VisualLoadService,
  selected: SelectedVisualDescription = mockSelectedVisual(),
  sessionId: string = "fixture-session"
): void {
  mockHeldSessionRoot(loadService.selection, { revision: 0, sessionId, value: selected });
}

/**
 * Creates a surface descriptor fixture of a plain `models\model`, which reads no alpha.
 *
 * @param overrides - Field values to override.
 * @returns Surface descriptor fixture.
 */
export function mockSurfaceDescriptor(overrides: Partial<XraySurfaceDescriptor> = {}): XraySurfaceDescriptor {
  return {
    bump: null,
    emission: null,
    environment: null,
    fade: null,
    isDistorting: false,
    isObjectLod: false,
    isShadowless: false,
    isTextureClamped: false,
    material: 1,
    terrain: null,
    shader: "models\\model",
    textures: ["models\\model"],
    library: {
      container: { kind: "directory", relativePath: "shaders.xr", root: "C:\\gamedata" },
      logicalPath: "shaders.xr",
    },
    declaration: {
      kind: "described",
      class: "MODEL",
      isAlphaUsed: false,
      alphaReference: 32,
      isStrictSorting: false,
    },
    draw: { kind: "opaque" },
    detail: null,
    samplers: [],
    ...overrides,
  };
}

/**
 * Creates a surface descriptor fixture with an alpha cut-out, like `models\model_aref`.
 *
 * @param overrides - Field values to override.
 * @returns Surface descriptor fixture that reads alpha.
 */
export function mockAlphaSurfaceDescriptor(overrides: Partial<XraySurfaceDescriptor> = {}): XraySurfaceDescriptor {
  return mockSurfaceDescriptor({
    declaration: {
      kind: "described",
      class: "MODEL",
      isAlphaUsed: true,
      alphaReference: 128,
      isStrictSorting: false,
    },
    draw: { kind: "alphaTested", reference: 200 },
    ...overrides,
  });
}

/**
 * Creates a material descriptor fixture with a resolved bump pair.
 *
 * @param overrides - Field values to override.
 * @returns Material descriptor fixture.
 */
export function mockMaterialDescriptor(overrides: Partial<XrayMaterialDescriptor> = {}): XrayMaterialDescriptor {
  return {
    material: 1,
    descriptor: {
      container: { kind: "directory", relativePath: "textures\\wpn\\wpn_ak74.thm", root: "C:\\gamedata" },
      logicalPath: "textures\\wpn\\wpn_ak74.thm",
    },
    declaration: { kind: "declared", mode: "use", name: "wpn\\wpn_ak74_bump" },
    bump: {
      mode: "use",
      virtualHeight: 0.05,
      bump: {
        reference: "wpn\\wpn_ak74_bump",
        resolution: {
          kind: "resolved",
          searchPath: "asset root",
          assets: [
            {
              container: { kind: "directory", relativePath: "textures\\wpn\\wpn_ak74_bump.dds", root: "C:\\gamedata" },
              logicalPath: "textures\\wpn\\wpn_ak74_bump.dds",
            },
          ],
        },
      },
      companion: {
        reference: "wpn\\wpn_ak74_bump#",
        resolution: {
          kind: "resolved",
          searchPath: "asset root",
          assets: [
            {
              container: {
                kind: "directory",
                relativePath: "textures\\wpn\\wpn_ak74_bump#.dds",
                root: "C:\\gamedata",
              },
              logicalPath: "textures\\wpn\\wpn_ak74_bump#.dds",
            },
          ],
        },
      },
    },
    outcome: "bumped",
    detail: null,
    ...overrides,
  };
}

/**
 * Creates a descriptor fixture of a located texture.
 *
 * @param overrides - Field values to override.
 * @returns Texture descriptor fixture.
 */
export function mockTextureDescriptor(overrides: Partial<AssetTextureDescriptor> = {}): AssetTextureDescriptor {
  return {
    size: 349_672,
    shape: { width: 512, height: 512, mipmapLevels: 10, format: "DXT5" },
    ...overrides,
  };
}

/**
 * Creates a texture dependency fixture of a submesh.
 *
 * @param overrides - Field values to override.
 * @returns Texture dependency resolved to a file.
 */
export function mockTextureDependency(overrides: Partial<VisualTextureDependency> = {}): VisualTextureDependency {
  return {
    reference: "wpn\\wpn_ak74",
    resolution: {
      kind: "resolved",
      searchPath: "asset root",
      assets: [
        {
          container: {
            kind: "directory",
            relativePath: "textures\\wpn\\wpn_ak74.dds",
            root: "C:\\gamedata",
          },
          logicalPath: "textures\\wpn\\wpn_ak74.dds",
        },
      ],
    },
    submeshIndex: 0,
    ...overrides,
  };
}

/**
 * Creates a baked motion fixture, whose duration follows its frame count and speed unless overridden.
 *
 * @param overrides - Field values to override.
 * @returns Motion bake fixture.
 */
export function mockVisualMotionBake(overrides: Partial<VisualMotionBake> = {}): VisualMotionBake {
  const bake: VisualMotionBake = {
    name: "norm_walk_fwd_1",
    frameCount: 3,
    boneCount: 2,
    animatedBoneCount: 2,
    // Three columns of the basis, then the translation.
    floatsPerBone: 12,
    duration: 0,
    speed: MOTION_DEFAULT_SPEED,
    ...overrides,
  };

  const speed: number = bake.speed && bake.speed > 0 ? bake.speed : MOTION_DEFAULT_SPEED;

  return { ...bake, duration: overrides.duration ?? bake.frameCount / (MOTION_SAMPLE_FPS * speed) };
}

/**
 * Creates empty model views, without submeshes or a skeleton.
 *
 * @param overrides - Field values to override.
 * @returns Model views fixture.
 */
export function mockVisualModelViews(overrides: Partial<IVisualModelViews> = {}): IVisualModelViews {
  return {
    submeshes: [],
    fit: { center: [0, 0, 0], radius: 1 },
    hasSkeleton: false,
    vertexCount: 0,
    levelCount: 1,
    ...overrides,
  };
}
