// Auto-generated rust bindings. Do not edit it manually.

import { Aabb, Sphere, Vector3d } from "#/types/xrf-math";
import { XrayResolution } from "#/types/xrf-vfs";

/** Identity and extent of one sector, taken from its visual headers without reading geometry. */
export type SectorOutline = {
  /** Index of the sector in the sectors chunk. */
  sector: number;
  /** Root visual of the sector. */
  root: number;
  /** Number of drawables the root reaches. */
  drawables: number;
  /** Declared extent of the sector; absent when it reaches no drawable. */
  bounds: VisualBounds | null;
};

/** Drawable of a sector that produced no geometry, with the reason. */
export type SectorSkip = {
  /** Index of the drawable in the level's visuals. */
  drawable: number;
  cause: VisualSkipCause;
  reason: string;
};

/** One bone of a visual's skeleton. */
export type VisualBone = {
  name: string;
  parent: string;
  /** Index of the parent in the same list, or `None` for a root or an unknown parent name. */
  parentIndex: number | null;
  /** Bind transform in model space, or `None` when the file has no IK chunk. */
  bindTransform: VisualTransform | null;
};

/**
 * Extent of a visual in renderer space, as a box and a sphere.
 *
 * Use `convert_declared_bounds` for the engine-space bounds of an OGF header.
 */
export type VisualBounds = {
  boundingBox: Aabb;
  boundingSphere: Sphere;
};

/** Resolved external textures and motions of a visual. */
export type VisualDependencies = {
  textures: Array<VisualTextureDependency>;
  motions: Array<VisualMotionDependency>;
};

/** Contents of a packed visual, without the buffer itself. */
export type VisualDescription = {
  version: number;
  modelType: number;
  modelTypeLabel: string;
  shaderId: number;
  /** Source object of the OGF, when the file records one. */
  sourceFile: string | null;
  /** Extent the header declares, in renderer space. */
  declaredBounds: VisualBounds;
  /** Extent of the packed geometry; absent when no submesh produced any. */
  computedBounds: VisualBounds | null;
  submeshes: Array<VisualSubmesh>;
  bones: Array<VisualBone>;
  /** Logical paths of the OMF files this visual plays motions from. */
  motionRefs: Array<string>;
  /** Names of the motions stored in the visual itself. */
  embeddedMotions: Array<string>;
  bufferLength: number;
};

/** Index range that draws one detail level. */
export type VisualDrawRange = {
  start: number;
  count: number;
};

/** Buffer sections and draw ranges of one submesh. */
export type VisualGeometry = {
  vertexCount: number;
  indexCount: number;
  positions: VisualSection;
  normals: VisualSection;
  /** Authored tangents, mirrored with the normals. */
  tangents: VisualSection;
  /** Authored binormals, mirrored with the normals. */
  binormals: VisualSection;
  uvs: VisualSection;
  indices: VisualSection;
  /** Skinning links, or `None` for geometry drawn as stored. */
  skin: VisualSkin | null;
  /** Index range of every detail level, finest first and never empty. */
  detailLevels: Array<VisualDrawRange>;
  bounds: VisualBounds;
};

/** Description of a baked motion, without its frames. */
export type VisualMotionBake = {
  name: string;
  /** Number of baked frames: the length of the longest key stream, not the count the motion declares. */
  frameCount: number;
  boneCount: number;
  /** Playing time in seconds, at the format's sample rate and the engine's playback speed. */
  duration: number | null;
  /** Playback speed as stored in the motion's definition. */
  speed: number | null;
  /** Number of bones the motion drives; the others keep their bind pose. */
  animatedBoneCount: number;
  /** Floats per bone transform in the baked buffer. */
  floatsPerBone: number;
};

/** Motion reference of a visual with its resolution. */
export type VisualMotionDependency = {
  reference: string;
  resolution: XrayResolution;
};

/** Byte range of one packed attribute in the geometry buffer. */
export type VisualSection = {
  byteOffset: number;
  byteLength: number;
};

/**
 * Buffer sections of one submesh's skinning links: [`VisualSkin::LINKS`] bone indices and as many weights per vertex.
 *
 * A vertex with fewer links is padded with bone 0 at weight 0.
 */
export type VisualSkin = {
  indices: VisualSection;
  weights: VisualSection;
};

/** Reason a submesh produced no geometry. */
export enum EVisualSkipCause {
  /** The storage form is not supported, such as a shared vertex or index container outside the file. */
  UNSUPPORTED = "unsupported",
  /** The geometry contradicts itself, such as a detail level reaching past its index buffer. */
  MALFORMED = "malformed",
}

/** Every `EVisualSkipCause` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type VisualSkipCause = `${EVisualSkipCause}`;

/** One drawable part of a visual: a child of a skeleton, or a whole single-level visual. */
export type VisualSubmesh = {
  index: number;
  modelType: number;
  modelTypeLabel: string;
  /**
   * X-Ray logical texture path, without an extension. A skeleton stores textures on its children, so its own texture
   * chunk is usually absent.
   */
  textureName: string | null;
  shaderName: string | null;
  content: VisualSubmeshContent;
};

/** Every `kind` the `VisualSubmeshContent` union is told apart by, so a switch or a comparison names one. */
export enum EVisualSubmeshContent {
  PACKED = "packed",
  SKIPPED = "skipped",
}

/** Packed geometry of a submesh, or the reason it has none. */
export type VisualSubmeshContent =
  { kind: "packed"; geometry: VisualGeometry } | { kind: "skipped"; cause: VisualSkipCause; reason: string };

/** Texture reference of a submesh with its resolution. */
export type VisualTextureDependency = {
  submeshIndex: number;
  reference: string;
  resolution: XrayResolution;
};

/** Transform in renderer space: three basis vectors and a translation. */
export type VisualTransform = {
  i: Vector3d;
  j: Vector3d;
  k: Vector3d;
  c: Vector3d;
};
