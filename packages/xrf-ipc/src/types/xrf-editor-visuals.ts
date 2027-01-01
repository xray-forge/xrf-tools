// Auto-generated rust bindings. Do not edit it manually.

import { ObjectInference } from "#/types/xray-object-rawdata";
import { AssetSource, AssetTextureDescriptor } from "#/types/xrf-editor-core";
import { XrayMaterialDescriptor, XraySurfaceDescriptor } from "#/types/xrf-material-xray-import";
import { SessionId } from "#/types/xrf-session";
import { XrayAsset, XrayRoots } from "#/types/xrf-vfs";
import { VisualDependencies, VisualDescription } from "#/types/xrf-visual";

/** Bone of an object as authored, with the physics set in the Actor Editor. */
export type SelectedObjectBone = {
  name: string;
  /** Parent bone, empty for the root. */
  parent: string;
  gameMaterial: string;
  /** Collision shape: `None`, `Box`, `Sphere` or `Cylinder`. */
  shape: string;
  /** Joint to the parent: `Rigid`, `Cloth`, `Joint`, `Wheel`, `None` or `Slider`. */
  joint: string;
  /** Mass in kilograms, or null when the object stores none. */
  mass: number | null;
};

/**
 * Contents of an SDK object that its compiled model does not show: authored surfaces and bones, mesh points, smoothing
 * and provenance.
 */
export type SelectedObjectDescription = {
  surfaces: Array<SelectedObjectSurface>;
  bones: Array<SelectedObjectBone>;
  meshCount: number;
  /** Points of every mesh, before the export splits them at seams and hard edges. */
  pointCount: number;
  faceCount: number;
  /** Distinct smoothing values over every face; `0` when no mesh stores smoothing. */
  smoothingGroupCount: number;
  motionReferences: Array<string>;
  /** Whether the object holds motions, which the compile writes into the OGF. */
  hasEmbeddedMotions: boolean;
  classScript: string | null;
  lods: string | null;
  /** Origin of a decompiled object, or null for an authored one. */
  provenance: SelectedObjectProvenance | null;
};

/** Provenance of a decompiled object, read from its sidecar. */
export type SelectedObjectProvenance = {
  /** Values the decompiler inferred or defaulted instead of reading. */
  inferred: Array<ObjectInference>;
};

/** Surface of an object as authored, including the parts its OGF drops. */
export type SelectedObjectSurface = {
  name: string;
  texture: string;
  /** Engine shader, which the OGF keeps. */
  shader: string;
  /** Shader the level compiler lights the surface by, which the OGF drops. */
  compilerShader: string;
  /** Game material, which sets impact sounds and breaking; the OGF drops it. */
  gameMaterial: string;
  isTwoSided: boolean;
  /** Faces drawn with this surface, over every mesh. */
  faceCount: number;
};

/** Contents of an opened visual and its source, described once at the open. */
export type SelectedVisualDescription = {
  source: AssetSource;
  /** Roots the visual was opened in, which later reads search. */
  roots: XrayRoots;
  description: VisualDescription;
  /** Resolution of the visual's own references, made at the open. */
  dependencies: VisualDependencies;
  /** Located texture files, keyed by logical path. */
  textures: { [key in string]: AssetTextureDescriptor };
  /** Materials the renderer builds for each declared texture, keyed by the reference as the mesh declares it. */
  materials: { [key in string]: XrayMaterialDescriptor };
  /** Draw description of each submesh, in the model's order. */
  surfaces: Array<XraySurfaceDescriptor>;
  /** A `textures.ltx` in the searched roots, or null; its declarations are not read. */
  texturesLtx: XrayAsset | null;
  /** Contents of the SDK object the model was compiled from, or null for a compiled model. */
  object: SelectedObjectDescription | null;
};

/** Request to measure the open model in a posed frame or its bind pose, without the hidden bones. */
export type VisualsMeasureModelRequest = {
  sessionId: SessionId;
  /** Session of the posed motion, or null for the bind pose. */
  motionId: SessionId | null;
  frame: number;
  /** Indices of the hidden bones, their descendants included. */
  hiddenBones: Array<number>;
};
