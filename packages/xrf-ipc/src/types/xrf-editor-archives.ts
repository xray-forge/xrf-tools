// Auto-generated rust bindings. Do not edit it manually.

import { ArchiveDescriptor, ArchiveFileDescriptor, ArchiveVolumeFormat } from "#/types/xrf-archive";
import { ArchivePackConfig, ArchivePatchConfig } from "#/types/xrf-archive-pack";
import { AssetTextureShape } from "#/types/xrf-editor-core";
import { SessionId } from "#/types/xrf-session";
import { ImageShape } from "#/types/xrf-texture";
import { XrayAssetContainer, XrayPathCollision, XrayRoots, XraySourceKind } from "#/types/xrf-vfs";

/** Job that compares two trees without writing. */
export const ARCHIVES_JOB_COMPARE = "archives.compare" as const;

/** Job that extracts a directory of the open subject. */
export const ARCHIVES_JOB_EXTRACT = "archives.extract" as const;

/** Job that packs a tree into volumes. */
export const ARCHIVES_JOB_PACK = "archives.pack" as const;

/** Job that publishes the difference between two trees as patch volumes. */
export const ARCHIVES_JOB_PATCH = "archives.patch" as const;

/** Job that unpacks a whole volume set. */
export const ARCHIVES_JOB_UNPACK = "archives.unpack" as const;

/** Every `kind` the `ArchiveAnimationBehavior` union is told apart by, so a switch or a comparison names one. */
export enum EArchiveAnimationBehavior {
  /** `BEH_RESET`: zero. */
  RESET = "reset",
  /** `BEH_CONSTANT`: holds the value of the nearest key, as every shipped channel does. */
  CONSTANT = "constant",
  /** `BEH_REPEAT`: plays the keyed range again from its start. */
  REPEAT = "repeat",
  /** `BEH_OSCILLATE`: plays the keyed range forwards and back. */
  OSCILLATE = "oscillate",
  /** `BEH_OFFSET`: repeats, with each pass starting where the last one ended. */
  OFFSET = "offset",
  /** `BEH_LINEAR`: continues along the slope at the end key. */
  LINEAR = "linear",
  /** Value without an engine name, kept as the stored number. */
  UNNAMED = "unnamed",
}

/** Behaviour of a channel outside its keys, `BEH_*` (`xrCore/Animation/Envelope.hpp`). */
export type ArchiveAnimationBehavior =
  /** `BEH_RESET`: zero. */
  | { kind: "reset" }
  /** `BEH_CONSTANT`: holds the value of the nearest key, as every shipped channel does. */
  | { kind: "constant" }
  /** `BEH_REPEAT`: plays the keyed range again from its start. */
  | { kind: "repeat" }
  /** `BEH_OSCILLATE`: plays the keyed range forwards and back. */
  | { kind: "oscillate" }
  /** `BEH_OFFSET`: repeats, with each pass starting where the last one ended. */
  | { kind: "offset" }
  /** `BEH_LINEAR`: continues along the slope at the end key. */
  | { kind: "linear" }
  /** Value without an engine name, kept as the stored number. */
  | { kind: "unnamed"; value: number };

/** One animated channel, summed up from its keys. */
export type ArchiveAnimationChannel = {
  /** Name of the animated value, which its position in the file decides; the file stores no name. */
  name: string;
  keys: number;
  /** Time of the first key in seconds, absent for a channel without keys. */
  firstSeconds: number | null;
  /** Time of the last key in seconds, absent for a channel without keys. */
  lastSeconds: number | null;
  /** Smallest value of any key, absent for a channel without keys. */
  minimum: number | null;
  /** Largest value of any key, absent for a channel without keys. */
  maximum: number | null;
  /** Behaviour before the first key. */
  behaviorBefore: ArchiveAnimationBehavior;
  /** Behaviour after the last key. */
  behaviorAfter: ArchiveAnimationBehavior;
  /** Names of the curve shapes the keys use, each once. */
  shapes: Array<string>;
};

/** Description of one object motion. */
export type ArchiveAnmDescription = {
  /** Name the editor saved the motion under, absent for 1,051 of the 1,221 shipped animations. */
  name: string | null;
  version: number;
  frameStart: number;
  frameEnd: number;
  /** Number of frames in the range, both ends included, as the engine's `Length` counts them. */
  frames: number;
  fps: number | null;
  /** Duration the engine plays the motion for, in seconds. A camera effect takes its lifetime from it. */
  durationSeconds: number | null;
  /** Number of keys in all channels. */
  keys: number;
  /** Time of the last key of any channel in seconds, absent when nothing is keyed. */
  keyedSeconds: number | null;
  /** One entry per channel, in the engine's channel order for every version of the file. */
  channels: Array<ArchiveAnimationChannel>;
};

/** Extent of a bounding box along each axis, without its position. */
export type ArchiveBounds = {
  width: number | null;
  height: number | null;
  depth: number | null;
};

/** One chunk of a container, with the chunks nested in its payload. */
export type ArchiveChunkNode = {
  /** Chunk id without the compression flag, as a format's constants write it. */
  id: number;
  /** Size of the payload in bytes. Children, when present, fill it completely. */
  size: number;
  /** Whether the id has `CFS_CompressMark`. The payload is then compressed data and is not walked. */
  isCompressed: boolean;
  /** Chunks nested in the payload, empty when it holds data. */
  children: Array<ArchiveChunkNode>;
};

/** Chunk tree of a file whose format has no describer. */
export type ArchiveChunksDescription = {
  /** Chunks in file order. */
  chunks: Array<ArchiveChunkNode>;
  /** Number of chunks in the tree, nested ones included. */
  nodes: number;
  /** Depth of the deepest branch. */
  depth: number;
  /** Unpacked size of the file in bytes, which the chunks fill completely. */
  size: number;
};

/** Every `kind` the `ArchiveDescribeError` union is told apart by, so a switch or a comparison names one. */
export enum EArchiveDescribeError {
  /**
   * Format without a describer, in a file that is not a chunked container either. The extension keeps its authored
   * spelling and is empty for a name without one.
   */
  NO_DESCRIBER = "noDescriber",
  /** Entry larger than the read policy allows for a read of the whole payload. */
  TOO_LARGE = "tooLarge",
}

/** Reason an entry was not described. */
export type ArchiveDescribeError =
  /**
   * Format without a describer, in a file that is not a chunked container either. The extension keeps its authored
   * spelling and is empty for a name without one.
   */
  | { kind: "noDescriber"; extension: string }
  /** Entry larger than the read policy allows for a read of the whole payload. */
  | { kind: "tooLarge"; size: number; maximum: number };

/** Every `kind` the `ArchiveDescribeScope` union is told apart by, so a switch or a comparison names one. */
export enum EArchiveDescribeScope {
  /** Merged name table of the open volumes. */
  VOLUMES = "volumes",
  /** Every source of a mounted world, as the engine searches them. */
  WORLD = "world",
}

/** Scope that a description's reference lookups searched. */
export type ArchiveDescribeScope =
  /** Merged name table of the open volumes. */
  | { kind: "volumes"; volumes: number }
  /** Every source of a mounted world, as the engine searches them. */
  | { kind: "world" };

/** One object of a level's detail library, with the amount planted. */
export type ArchiveDetailEntry = {
  /** Position in the library, stored in six bits of a slot. */
  index: number;
  /** Number of slot corners in the whole grid that plant this object. */
  plantedCorners: number;
  model: ArchiveDetailModel;
};

/** Description of a level's detail layer. */
export type ArchiveDetailLibraryDescription = {
  version: number;
  sizeX: number;
  sizeZ: number;
  /** Number of grid cells, `size_x * size_z`. */
  slots: number;
  /** Number of cells that plant at least one object. */
  plantedSlots: number;
  /** Extent of the grid along each axis, in metres. */
  coversX: number | null;
  coversZ: number | null;
  /** Detail objects, in file order. */
  entries: Array<ArchiveDetailEntry>;
};

/** Description of one detail object. */
export type ArchiveDetailModel = {
  /** Blender of the object, a definition in `shaders.xr`, so it is text and not a file reference. */
  shader: string;
  /** Texture of the object, absent when it names none. */
  texture: ArchiveReference | null;
  minScale: number | null;
  maxScale: number | null;
  /** Whether the renderer sways the object in the wind, that is, `DO_NO_WAVING` is not set. */
  isWaving: boolean;
  /** Bits of the flag word without a known name. */
  unnamedFlags: number;
  vertices: number;
  triangles: number;
  /** Extent of the mesh before a slot's scale applies, absent for a model without a mesh. */
  bounds: ArchiveBounds | null;
};

/** Description of one trained evaluation function. */
export type ArchiveEfdDescription = {
  builderVersion: number;
  dataFormat: number;
  /** Slot of the base function table that this function registers in. */
  functionType: number;
  minimumResult: number | null;
  maximumResult: number | null;
  /** Number of discrete buckets of each input, in file order. */
  variableRanges: Array<number>;
  /** Base function each input reads its value from. */
  variableKinds: Array<number>;
  patterns: Array<ArchiveEfdPattern>;
  /** Number of weights. The file stores no count, because the patterns determine it. */
  weights: number;
};

/** One term of an evaluation function. */
export type ArchiveEfdPattern = {
  /** Inputs the term reads, as positions in the function's variable list. */
  variables: Array<number>;
  /**
   * Number of weights of the term, the product of its inputs' ranges, which the file does not store. Absent when the
   * term names an unknown input.
   */
  weights: number | null;
};

/** Description of one entry, with the scope its references were looked up in. */
export type ArchiveFileDescription = {
  scope: ArchiveDescribeScope;
  format: ArchiveFormatDescription;
};

/** Every `kind` the `ArchiveFormatDescription` union is told apart by, so a switch or a comparison names one. */
export enum EArchiveFormatDescription {
  CHUNKS = "chunks",
  SPAWN = "spawn",
  LEVEL_SPAWN = "levelSpawn",
  ANM = "anm",
  DETAIL = "detail",
  DETAIL_LIBRARY = "detailLibrary",
  LEVEL_ENV_MOD = "levelEnvMod",
  LEVEL_FOG_VOL = "levelFogVol",
  LEVEL_GAME = "levelGame",
  GAME_MTL = "gameMtl",
  LEVEL_HOM = "levelHom",
  LEVEL_GEOM = "levelGeom",
  LIGHT_ANIM = "lightAnim",
  SHADER_COMPILER = "shaderCompiler",
  SOUND_ENVIRONMENT = "soundEnvironment",
  LEVEL_LIGHTS = "levelLights",
  LEVEL_PS_STATIC = "levelPsStatic",
  LEVEL_SND_STATIC = "levelSndStatic",
  LEVEL_SOM = "levelSom",
  LEVEL_WALLMARKS = "levelWallmarks",
  EFD = "efd",
  LEVEL = "level",
  LEVEL_AI = "levelAi",
  LEVEL_COLLISION = "levelCollision",
  OMF = "omf",
  PARTICLES = "particles",
  PPE = "ppe",
  SHADERS = "shaders",
  THM = "thm",
  UNSUPPORTED = "unsupported",
}

/** Description of an entry that the explorer cannot draw, by format. */
export type ArchiveFormatDescription =
  | { kind: "chunks"; description: ArchiveChunksDescription }
  | { kind: "spawn"; description: ArchiveSpawnDescription }
  | { kind: "levelSpawn"; description: ArchiveLevelSpawnDescription }
  | { kind: "anm"; description: ArchiveAnmDescription }
  | { kind: "detail"; description: ArchiveDetailModel }
  | { kind: "detailLibrary"; description: ArchiveDetailLibraryDescription }
  | { kind: "levelEnvMod"; description: ArchiveLevelEnvModDescription }
  | { kind: "levelFogVol"; description: ArchiveLevelFogVolDescription }
  | { kind: "levelGame"; description: ArchiveLevelGameDescription }
  | { kind: "gameMtl"; description: ArchiveGameMtlDescription }
  | { kind: "levelHom"; description: ArchiveLevelHomDescription }
  | { kind: "levelGeom"; description: ArchiveLevelGeomDescription }
  | { kind: "lightAnim"; description: ArchiveLightAnimDescription }
  | { kind: "shaderCompiler"; description: ArchiveShaderCompilerDescription }
  | { kind: "soundEnvironment"; description: ArchiveSoundEnvironmentDescription }
  | { kind: "levelLights"; description: ArchiveLevelLightsDescription }
  | { kind: "levelPsStatic"; description: ArchiveLevelPsStaticDescription }
  | { kind: "levelSndStatic"; description: ArchiveLevelSndStaticDescription }
  | { kind: "levelSom"; description: ArchiveLevelSomDescription }
  | { kind: "levelWallmarks"; description: ArchiveLevelWallmarksDescription }
  | { kind: "efd"; description: ArchiveEfdDescription }
  | { kind: "level"; description: ArchiveLevelDescription }
  | { kind: "levelAi"; description: ArchiveLevelAiDescription }
  | { kind: "levelCollision"; description: ArchiveLevelCollisionDescription }
  | { kind: "omf"; description: ArchiveOmfDescription }
  | { kind: "particles"; description: ArchiveParticlesDescription }
  | { kind: "ppe"; description: ArchivePpeDescription }
  | { kind: "shaders"; description: ArchiveShadersDescription }
  | { kind: "thm"; description: ArchiveThmDescription }
  | { kind: "unsupported"; reason: ArchiveDescribeError };

/** Description of the game material library. */
export type ArchiveGameMtlDescription = {
  version: number;
  materials: Array<ArchiveGameMtlMaterial>;
  /** Number of material pairs, which decide the sounds and effects where two materials meet. */
  pairs: number;
  /** Number of pairs with a parent pair, from which the editor takes their unset properties. */
  inheritingPairs: number;
  /** Properties the pairs declare, with the number of pairs that declare each. */
  properties: Array<ArchiveGameMtlProperty>;
};

/** One game material. */
export type ArchiveGameMtlMaterial = {
  /** Id of the material in the library, which collision faces store instead of the name. */
  id: number;
  name: string;
  /** Description text, absent when the material has no description chunk. */
  description: string | null;
  /** Names of the set flags. */
  flags: Array<string>;
  friction: number | null;
  bouncing: number | null;
  /** Share of a bullet let through, where 1 is straight through. */
  shootFactor: number | null;
  /** Ease of walking through the material; below 1 the engine slows the walker down. */
  flotationFactor: number | null;
  /** Rate at which standing in the material costs health. */
  injuriousSpeed: number | null;
  /** Share of sound let through, where 1 is fully heard. */
  soundOcclusionFactor: number | null;
};

/** One property a material pair can declare, with the number of pairs that declare it. */
export type ArchiveGameMtlProperty = {
  name: string;
  pairs: number;
};

/** Description of a level's navigation grid, from its 56-byte header. */
export type ArchiveLevelAiDescription = {
  version: number;
  nodes: number;
  /** Distance between nodes on the ground plane, in metres. */
  nodeSize: number | null;
  /** Height one node spans, which decides whether a step is walkable. */
  nodeHeight: number | null;
  bounds: ArchiveBounds;
  /** Guid of the grid, which a spawn set built against it stores as its graph guid. */
  guid: string;
  size: number;
};

/** Totals of a level bundle. */
export type ArchiveLevelBundle = {
  /** Version of the compiler that built the bundle, `hdrLEVEL::XRLC_version`. */
  xrlcVersion: number;
  /** Quality of the compiler run, `hdrLEVEL::XRLC_quality`. */
  xrlcQuality: number;
  /** Number of rows in the shader table, which faces refer to by position. */
  surfaces: number;
  /** Number of distinct shader names the surfaces use. */
  shaders: number;
  /** Number of distinct shader names the library does not define; zero without a library. */
  undefinedShaders: number;
  /** Number of distinct textures the surfaces bind. */
  textures: number;
  /** Number of distinct textures missing from the browsed subject. */
  absentTextures: number;
  /** Blender library the shader names were looked up in, absent when the subject has none. */
  library: ArchiveReference | null;
  /** Whether the file has a shader table. */
  hasShaderTable: boolean;
};

/** Description of a level's collision mesh, from its 36-byte header. */
export type ArchiveLevelCollisionDescription = {
  version: number;
  vertices: number;
  faces: number;
  bounds: ArchiveBounds;
  size: number;
};

/** Description of a compiled level bundle. */
export type ArchiveLevelDescription = {
  bundle: ArchiveLevelBundle;
  surfaces: Array<ArchiveLevelSurface>;
};

/** Every `kind` the `ArchiveLevelEntry` union is told apart by, so a switch or a comparison names one. */
export enum EArchiveLevelEntry {
  SKIPPED = "skipped",
  UNUSABLE = "unusable",
  DRAWN = "drawn",
}

/** Content of one shader table row, in the three forms the renderer tells apart. */
export type ArchiveLevelEntry =
  | { kind: "skipped" }
  | { kind: "unusable"; raw: string }
  | { kind: "drawn"; shader: ArchiveLevelShader; textures: Array<ArchiveReference> };

/** Description of a level's local weather overrides. */
export type ArchiveLevelEnvModDescription = {
  version: number;
  modifiers: Array<ArchiveLevelEnvModifier>;
};

/** One local weather override of a level. */
export type ArchiveLevelEnvModifier = {
  /** Radius of the override in metres, at which its linear falloff ends. */
  radius: number | null;
  /** Share of the override mixed in at its centre. */
  power: number | null;
  farPlane: number | null;
  fogDensity: number | null;
  /**
   * Names of the values the engine mixes in. A file below version `0x0016` has no flag word, and the engine mixes in
   * all of them (`use_flags.one()`).
   */
  usedParameters: Array<string>;
  /** Whether the file states which values to use, rather than all of them being assumed. */
  declaresParameters: boolean;
};

/** Description of a level's volumetric fog. */
export type ArchiveLevelFogVolDescription = {
  version: number;
  volumes: Array<ArchiveLevelFogVolume>;
  /** Number of obstacles in all fog volumes. */
  obstacles: number;
};

/** One volumetric fog volume of a level. */
export type ArchiveLevelFogVolume = {
  /** Config with the simulation settings, an LTX under `$game_config$`; absent when the volume names none. */
  profile: ArchiveReference | null;
  /** Number of obstacles the simulation flows around. */
  obstacles: number;
};

/** Description of a level's game data. */
export type ArchiveLevelGameDescription = {
  /** Respawn points, grouped by kind. */
  spawns: Array<ArchiveLevelGameSpawn>;
  rpoints: number;
  ways: number;
  /** Number of points in all patrol paths. */
  wayPoints: number;
  /** Number of patrol paths without points. */
  emptyWays: number;
};

/** One kind of respawn point of a level, with its number of points. */
export type ArchiveLevelGameSpawn = {
  /** Name of the kind, absent when the engine has none. */
  label: string | null;
  /** Kind as stored, since a file may hold one without a name. */
  kind: number;
  points: number;
  /** Number of points of this kind that name a spawn preset, which only item points do. */
  profiled: number;
};

/** Description of a level's render geometry. */
export type ArchiveLevelGeomDescription = {
  /** Whether this is `level.geomX`, the geometry the renderer draws at a distance. */
  isDetail: boolean;
  vertexBuffers: number;
  indexBuffers: number;
  vertices: number;
  indices: number;
  /** Number of triangles in the index buffers, read as triangle lists. */
  triangles: number;
  /** Number of progressive meshes, which lose detail with distance; `level.geomX` has none. */
  progressiveMeshes: number;
  /** Number of detail levels of all progressive meshes. */
  detailLevels: number;
  /** Vertex layouts of the buffers, grouped. */
  layouts: Array<ArchiveLevelGeomLayout>;
  size: number;
};

/** One vertex layout of a level's geometry, with the buffers and vertices that use it. */
export type ArchiveLevelGeomLayout = {
  /** Size of one vertex in bytes. */
  stride: number;
  /** Number of elements in the vertex declaration. */
  elements: number;
  buffers: number;
  vertices: number;
};

/** Description of a level's occlusion mesh. */
export type ArchiveLevelHomDescription = {
  version: number;
  triangles: number;
  /** Extent of the occluders, absent for an empty mesh. */
  bounds: ArchiveBounds | null;
};

/** Description of a level's compiled lights. */
export type ArchiveLevelLightsDescription = {
  lights: number;
  /** Number of lights the runtime turns into light sources: the point lights of the chunk it reads. */
  used: number;
  /** Every chunk of the file, including those that hold no lights. */
  groups: Array<ArchiveLevelLightsGroup>;
  /** Extent of the light positions, absent for a file without lights. */
  bounds: ArchiveBounds | null;
};

/** One chunk of a level's compiled light list. */
export type ArchiveLevelLightsGroup = {
  /** Id of the chunk. */
  id: number;
  lights: number;
  /** Number of point lights, the only ones the runtime turns into light sources. */
  point: number;
  /** Whether the engine reads this chunk: `CLight_DB::LoadHemi` takes `fsL_HEADER` and ignores the rest. */
  isReadByEngine: boolean;
  /** Whether the payload holds lights, rather than bytes kept as they are. */
  isLights: boolean;
};

/** Description of the particle effects placed on a level. */
export type ArchiveLevelPsStaticDescription = {
  version: number;
  placements: number;
  /** Number of placements that only some multiplayer modes load, never a single-player game. */
  restricted: number;
  /** Placed effects, grouped by name. */
  effects: Array<ArchiveLevelPsStaticEffect>;
};

/** One particle effect placed on a level, with its number of placements. */
export type ArchiveLevelPsStaticEffect = {
  /** Name of the effect, a definition in `particles.xr`, so it is text and not a file reference. */
  name: string;
  placements: number;
  /** Number of placements that only some multiplayer modes load, never a single-player game. */
  restricted: number;
};

/** Blender a surface draws with, and whether the browsed subject defines it. */
export type ArchiveLevelShader = {
  name: string;
  status: ArchiveReferenceStatus;
};

/** Description of the sounds placed on a level. */
export type ArchiveLevelSndStaticDescription = {
  /** Number of sounds that play only at certain hours of the day. */
  scheduled: number;
  sounds: Array<ArchiveLevelSndStaticSound>;
};

/** One sound placed on a level. */
export type ArchiveLevelSndStaticSound = {
  /** Sound file, absent when the record names none. */
  sound: ArchiveReference | null;
  volume: number | null;
  frequency: number | null;
  /**
   * Whether the sound plays only at certain hours of the day, as four of the 670 shipped ones do. Two zero bounds mean
   * no limit.
   */
  isScheduled: boolean;
  activeFrom: number;
  activeTo: number;
};

/** Description of a level's sound occlusion mesh. */
export type ArchiveLevelSomDescription = {
  version: number;
  triangles: number;
  /** Number of triangles that occlude from both sides, for each of which the loader adds a second, reversed face. */
  twoSided: number;
  /** Number of faces the sound renderer uses, reversed ones included. */
  faces: number;
  /** Smallest and largest share of sound a face lets through, absent for an empty mesh. */
  minimumOcclusion: number | null;
  maximumOcclusion: number | null;
  /** Extent of the occluders, absent for an empty mesh. */
  bounds: ArchiveBounds | null;
};

/** Description of a level's spawn list. */
export type ArchiveLevelSpawnDescription = {
  objects: number;
  /** Spawned objects, grouped by config section. */
  sections: Array<ArchiveLevelSpawnSection>;
  /** Extent of the object positions, absent for an empty list. */
  bounds: ArchiveBounds | null;
  size: number;
};

/** One config section of a level's spawn list, with its number of objects. */
export type ArchiveLevelSpawnSection = {
  /** Name of the LTX section the objects are created from. */
  name: string;
  objects: number;
};

/** One row of the level's shader table. */
export type ArchiveLevelSurface = {
  index: number;
  entry: ArchiveLevelEntry;
};

/** One material of a level's baked decals. */
export type ArchiveLevelWallmarkSlot = {
  /** Blender of the decals, a definition in `shaders.xr`, so it is text and not a file reference. */
  shader: string;
  /** Texture of the decals, absent for an empty slot, for which the exporter writes no names. */
  texture: ArchiveReference | null;
  marks: number;
  /** Number of vertices in the slot's decals. */
  vertices: number;
};

/** Description of a level's baked decals. */
export type ArchiveLevelWallmarksDescription = {
  slots: Array<ArchiveLevelWallmarkSlot>;
  marks: number;
  /** Number of vertices in all decals. */
  vertices: number;
};

/** Description of the colour animation library. */
export type ArchiveLightAnimDescription = {
  version: number;
  /** Whether the colours are stored with red and blue swapped, which the engine corrects on load. */
  isBgr: boolean;
  items: Array<ArchiveLightAnimItem>;
  /** Number of keys in all animations. */
  keys: number;
};

/** One colour animation. */
export type ArchiveLightAnimItem = {
  /** Name that lights, glows and particle effects refer to the animation by. */
  name: string;
  fps: number | null;
  frames: number;
  /** Duration in seconds, absent for an animation whose frame rate is not positive. */
  durationSeconds: number | null;
  keys: number;
};

/** Totals of a motion bank. */
export type ArchiveOmfBank = {
  version: number;
  /** Whether the version stores motion marks, which version 3 does not. */
  carriesMarks: boolean;
  motions: number;
  /** Number of motions flagged `esmFX`, which play on a bone rather than on a part. */
  effects: number;
  bones: number;
  frames: number;
  /** Total duration of the motions in seconds, at the format's fixed frame rate and without playback speed. */
  durationSeconds: number | null;
  /** Number of motions whose payload has another name than the motion. */
  divergingLabels: number;
  /** Number of motions with at least one mark. */
  markedMotions: number;
  /** Number of motions whose declared falloff the engine replaces on load. */
  replacedFalloffs: number;
};

/** Blending of a motion in and out, in the values the engine uses. */
export type ArchiveOmfBlend = {
  /** Blend-in value of the engine, `1.5 × Dequantize(accrue)`. */
  accrue: number | null;
  /** Blend-out value of the engine, after it replaces the declared one if needed. */
  falloff: number | null;
  declaredAccrue: number | null;
  declaredFalloff: number | null;
  /** Whether the engine replaces the declared falloff. */
  isFalloffReplaced: boolean;
};

/** Description of one motion bank. */
export type ArchiveOmfDescription = {
  bank: ArchiveOmfBank;
  parts: Array<ArchiveOmfPart>;
  /** Motions in file order, by which the engine pairs them too. */
  motions: Array<ArchiveOmfMotion>;
};

/** One named mark of a motion, `motion_marks`. */
export type ArchiveOmfMark = {
  name: string;
  /** Intervals the mark covers, in file order. */
  intervals: Array<ArchiveOmfMarkInterval>;
};

/** One interval of a motion mark, in seconds from the start of the motion. */
export type ArchiveOmfMarkInterval = {
  from: number | null;
  to: number | null;
};

/** One motion of a bank. */
export type ArchiveOmfMotion = {
  /** Name the engine finds the motion by. It comes from the definition, not from the payload's label. */
  name: string;
  frames: number;
  /** Duration in seconds at the format's fixed 30 fps, without playback speed. */
  durationSeconds: number | null;
  /** Duration in seconds at the playback speed, or `None` when the engine reads a speed of zero. */
  playbackSeconds: number | null;
  speed: ArchiveOmfQuantized;
  power: ArchiveOmfQuantized;
  blend: ArchiveOmfBlend;
  target: ArchiveOmfTarget;
  /** Names of the set flags, in bit order. */
  flags: Array<string>;
  /** Bits of the flag word without a known name. */
  unnamedFlags: number;
  marks: Array<ArchiveOmfMark>;
  /** Whether the payload's label differs from the motion's name. */
  hasDivergingLabel: boolean;
};

/** One part of a bank's partition. */
export type ArchiveOmfPart = {
  name: string;
  /** Bones the part drives, in file order. */
  bones: Array<string>;
  /** Number of the bank's cycles that play on the part. */
  cycles: number;
};

/** Playback value of a motion, as the engine reads it and as the file stores it. */
export type ArchiveOmfQuantized = {
  /** Value the engine reads, after quantization. */
  value: number | null;
  /** Value the file stores. */
  declared: number | null;
  /** Whether the declared value is outside the quantizer's range. */
  isClamped: boolean;
};

/** Every `kind` the `ArchiveOmfTarget` union is told apart by, so a switch or a comparison names one. */
export enum EArchiveOmfTarget {
  PART = "part",
  BONE = "bone",
  UNNAMED = "unnamed",
}

/** Target a motion plays on. */
export type ArchiveOmfTarget =
  | { kind: "part"; index: number; name: string | null }
  | { kind: "bone"; index: number; name: string | null }
  | { kind: "unnamed" };

/** Overridden and unreachable copies of a subject's engine paths. */
export type ArchiveOverrideReport = {
  /** Engine paths held in more than one copy, winner first, ordered by path. */
  overridden: Array<ArchiveWorldEntry>;
  /** Copies no lookup reaches, because another entry of the same source already has their engine path. */
  unreachable: Array<XrayPathCollision>;
};

/** Description of the particle library. */
export type ArchiveParticlesDescription = {
  library: ArchiveParticlesLibrary;
  effects: Array<ArchiveParticlesEffect>;
  groups: Array<ArchiveParticlesGroup>;
};

/** One particle effect of the library. */
export type ArchiveParticlesEffect = {
  name: string;
  /** Maximum number of particles alive at once, `max_particles`. */
  maxParticles: number;
  /** Duration of the effect in seconds, absent when it runs until stopped. */
  timeLimit: number | null;
  /**
   * Blender of the sprite, a definition in `shaders.xr`, so it is text and not a file reference; absent for an effect
   * without a sprite.
   */
  shader: string | null;
  /** Texture of the sprite, absent for an effect without one. */
  texture: ArchiveReference | null;
  /** Kinds of the effect's actions, each once, in the order of first use. */
  actions: Array<string>;
  /** Number of actions, including repeated kinds. */
  actionsCount: number;
  flags: number;
};

/** Effect that a group names, and whether this library defines it. */
export type ArchiveParticlesEffectName = {
  name: string;
  isDefined: boolean;
};

/** One particle group of the library, with the effects it plays. */
export type ArchiveParticlesGroup = {
  name: string;
  /** Duration of the group in seconds; zero without a limit. */
  timeLimit: number | null;
  effects: Array<ArchiveParticlesGroupEffect>;
};

/** One effect slot of a group, with the child effects it starts. */
export type ArchiveParticlesGroupEffect = {
  effect: ArchiveParticlesEffectName;
  onBirth: ArchiveParticlesEffectName | null;
  onPlay: ArchiveParticlesEffectName | null;
  onDead: ArchiveParticlesEffectName | null;
  /** Start and stop of the slot in seconds from the start of the group, `time_0` and `time_1`. */
  from: number | null;
  to: number | null;
  flags: number;
};

/** Totals of a particle library. */
export type ArchiveParticlesLibrary = {
  version: number;
  effects: number;
  groups: number;
  /** Number of actions in all effects. */
  actions: number;
  /** Number of distinct textures of the effects. Many effects share one: vanilla has 125 for 921 effects. */
  textures: number;
  /** Number of distinct textures missing from the browsed subject. */
  absentTextures: number;
  /** Number of distinct effect names the groups use but the library does not define. */
  undefinedEffects: number;
};

/** One colour parameter of an effect, with its three channels. */
export type ArchivePpeColor = {
  name: string;
  /**
   * `m_fBase`, stored before the envelopes and never read at runtime: `update` builds the colour from the channels
   * alone.
   */
  base: number | null;
  /** Number of keys in all three channels. */
  keys: number;
  /** Duration of the longest channel in seconds, which counts towards the effect's length. */
  lengthSeconds: number | null;
  channels: Array<ArchiveAnimationChannel>;
};

/** Colour grading of an effect, stored only by version 2. */
export type ArchivePpeColorMap = {
  /** Gradient texture of the grading, absent when the effect names none. */
  texture: ArchiveReference | null;
  /** Share of the graded colour mixed in over time. */
  influence: ArchiveAnimationChannel;
  /** Whether the effect grades colours, which its texture name decides regardless of the influence. */
  isUsed: boolean;
};

/** Description of one post-process effect. */
export type ArchivePpeDescription = {
  version: number;
  /** Duration of the effect in seconds: the longest span of a parameter, not the time of the last key. */
  lengthSeconds: number | null;
  /** Number of keys in all parameters. */
  keys: number;
  /** Three colour parameters, in file order. */
  colors: Array<ArchivePpeColor>;
  /** Seven scalar parameters, in file order. */
  values: Array<ArchiveAnimationChannel>;
  /** Colour grading, absent below version 2. */
  colorMap: ArchivePpeColorMap | null;
};

/**
 * Serialized view of an [`ArchiveProject`], a volume set merged into a single name table. It borrows the project, so
 * sending the subject copies none of its rows.
 *
 * Entries merge by their registered path, so one authored name under two entry points stays two entries
 * ([`ArchiveDescriptor::join_entry_name`]).
 */
export type ArchiveProject = {
  /** Volumes in merge order. The later one wins, so searching them as separate sources needs the reverse order. */
  archives: Array<ArchiveDescriptor>;
  /** Entries by their name within the project. */
  files: { [key in string]: ArchiveFileDescriptor };
  /** Entries that a later volume overwrote in the merge, in the order they were displaced. */
  shadowed: Array<ArchiveFileDescriptor>;
  /**
   * Path of the only volume when one file was read, or the common parent directory of the volumes. Mounting it reaches
   * exactly the entries of this project.
   */
  root: string;
  /** Total size of the merged entries unpacked, in bytes. */
  sizeReal: number;
};

/** One file that a description names, with its lookup result. */
export type ArchiveReference = {
  /** Name as authored, in engine style and without the extension the loader adds. */
  name: string;
  /** Engine path the name was looked up as, or `None` when the name cannot form a logical path. */
  path: string | null;
  /** Name under which the open subject lists the file, used to select it in the tree. */
  entry: string | null;
  status: ArchiveReferenceStatus;
};

/** Whether the browsed subject holds a referenced file. */
export enum EArchiveReferenceStatus {
  PRESENT = "present",
  ABSENT = "absent",
  UNKNOWN = "unknown",
}

/** Every `EArchiveReferenceStatus` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchiveReferenceStatus = `${EArchiveReferenceStatus}`;

/** Sources the open subject searches for an engine path. */
export type ArchiveResolution = {
  /** Searched sources, highest priority first; the first one that holds a path provides the file. */
  sources: Array<ArchiveResolutionSource>;
  /** Named sources that could not be opened and are left out of the search. */
  unread: Array<ArchiveUnreadSource>;
};

/** One source the open subject searches. */
export type ArchiveResolutionSource = {
  /** Root of a loose tree, or the directory that holds a volume set. */
  path: string;
  /** Name of the directory or volume set. */
  label: string;
  /** Whether the source is a loose tree or a set of volumes. */
  kind: XraySourceKind;
  /**
   * Origin in the mount plan: an `fsgame.ltx` alias such as `$game_data$`, or `root` or `volumes` for a path named
   * directly. Absent when no plan named the source.
   */
  origin: string | null;
  /** Opened root that led to this source. */
  searchPath: string;
  /** Logical path the source mounts at; empty for a complete root. */
  base: string;
  /** Number of engine paths in the source, before a source ahead of it overrides any. */
  entries: number;
  /** Volumes merged into this source, in lookup order; empty for a loose tree. */
  volumes: Array<ArchiveResolutionVolume>;
};

/** One volume of a set, listed in lookup order. */
export type ArchiveResolutionVolume = {
  /** Path of the volume file. */
  path: string;
  /** Layout of the volume file. */
  format: ArchiveVolumeFormat;
  /** Number of entries in the volume's name table, before the merge overrides any. */
  entries: number;
  /** Total size of the entries as stored, in bytes. */
  sizeCompressed: number;
  /** Total size of the entries unpacked, in bytes. */
  sizeReal: number;
  /**
   * Root the volume unpacks under: the `[header] entry_point` of a `.db` volume without its alias, or the mount prefix
   * of an `.xrfdb` volume.
   */
  outputRootPath: string;
};

/** Description of the compiler shader library. */
export type ArchiveShaderCompilerDescription = {
  shaders: Array<ArchiveShaderCompilerShader>;
};

/** One compiler shader. */
export type ArchiveShaderCompilerShader = {
  /** Name that surfaces declare, which the renderer's blender library uses too. */
  name: string;
  /** Names of the set compiler flags. */
  flags: Array<string>;
  vertexTranslucency: number | null;
  vertexAmbient: number | null;
  /** Lightmap texels per unit of length. */
  lightmapDensity: number | null;
};

/** One blender of the library, the definition behind a shader name. */
export type ArchiveShadersBlender = {
  /** Shader name that meshes, level surfaces and configs refer to. */
  name: string;
  /** Class tag, which decides the compiled passes and the meaning of the properties. */
  class: string;
  /** Format version of the class, which decides the order in which its `Load` reads the properties. */
  version: number;
  /** Name of the machine the SDK last saved the blender on, empty when none is stored. */
  computer: string;
  /** Save time as the SDK stored it: a `u32` in an SDK format, not a known date. */
  time: number;
  properties: Array<ArchiveShadersProperty>;
};

/** Description of the blender library. */
export type ArchiveShadersDescription = {
  library: ArchiveShadersLibrary;
  blenders: Array<ArchiveShadersBlender>;
};

/** Totals of a blender library. */
export type ArchiveShadersLibrary = {
  blenders: number;
  /** Number of distinct class tags, fifteen in every checked library. */
  classes: number;
  /** Number of distinct textures the blenders name, without the slots the renderer fills. */
  textures: number;
  /** Number of distinct named textures missing from the browsed subject. */
  absentTextures: number;
};

/** One property of a blender. */
export type ArchiveShadersProperty = {
  name: string;
  /** Type of the property, named as in `xrEngine/Properties.h`. */
  kind: string;
  /** Value as text, empty for a marker, which has none. */
  value: string;
  /** Texture file of a texture property, absent when it names a slot the renderer fills. */
  texture: ArchiveReference | null;
};

/** Copy of an engine path that no lookup reaches. */
export type ArchiveShadowedCopy = {
  /** Location of this copy: a file on disk, or an entry of a volume. */
  container: XrayAssetContainer;
  /** Unpacked size in bytes, as recorded by the mount that holds this copy. */
  sizeReal: number;
};

/** One reverb preset. */
export type ArchiveSoundEnvironment = {
  /** Name that a level's sound environments refer to the preset by. */
  name: string;
  version: number;
  /** Decay time of the reverb, in seconds. */
  decayTime: number | null;
  /** Room effect level at low and at high frequencies, in hundredths of a decibel. */
  room: number | null;
  roomHf: number | null;
  /** Apparent size of the space, in metres. */
  environmentSize: number | null;
  /** EAX preset it was made from, stored only since version 4. */
  environment: number | null;
};

/** Description of the sound environment library. */
export type ArchiveSoundEnvironmentDescription = {
  environments: Array<ArchiveSoundEnvironment>;
};

/** Description of a game spawn, from its header and the sizes of its sections. */
export type ArchiveSpawnDescription = {
  version: number;
  /** Guid of this build of the spawn, which saved games are bound to. */
  guid: string;
  /** Guid of the game graph the spawn was built against. */
  graphGuid: string;
  objects: number;
  levels: number;
  /** Top-level sections with their sizes, in file order. */
  sections: Array<ArchiveSpawnSection>;
  size: number;
};

/** One top-level section of a game spawn. */
export type ArchiveSpawnSection = {
  id: number;
  /** Name of the section, absent for an id the format does not know. */
  label: string | null;
  size: number;
};

/** Every `kind` the `ArchiveSubject` union is told apart by, so a switch or a comparison names one. */
export enum EArchiveSubject {
  /** Volumes at one path, merged into a single name table. */
  VOLUMES = "volumes",
  /** Game directory read as the engine mounts it, with its archives and loose files together. */
  WORLD = "world",
}

/**
 * Subject open in the explorer: a set of volumes, or a whole mounted world.
 *
 * Each variant keeps the roots it reads through, so a reader that needs a whole search, such as the visuals viewer,
 * can mount the same arrangement for either kind.
 */
export type ArchiveSubject =
  /** Volumes at one path, merged into a single name table. */
  | {
      kind: "volumes";
      project: ArchiveProject;
      /** Every volume under the project's root. */
      roots: XrayRoots;
    }
  /** Game directory read as the engine mounts it, with its archives and loose files together. */
  | {
      kind: "world";
      world: ArchiveWorld;
      /** Roots the world was opened over, used to list it again after a commit. */
      roots: XrayRoots;
    };

/** Bump declaration of a texture descriptor, `THM_CHUNK_BUMP`. */
export type ArchiveThmBump = {
  modeLabel: string;
  mode: number;
  /** Height the bump generator uses; never read at runtime. */
  virtualHeight: number | null;
  /** Bump texture, absent when the chunk names none. */
  texture: ArchiveReference | null;
  /** Whether the engine resolves the texture: the mode uses a bump and the name is not empty. */
  isUsed: boolean;
};

/** Declared texture size that differs from the size of the texture beside the descriptor. */
export type ArchiveThmDeclaredSize = {
  width: number;
  height: number;
  /** Whether the declared size is the source strip of a cube map: six faces wide, one face tall. */
  isCubeStrip: boolean;
};

/** Description of one texture descriptor. */
export type ArchiveThmDescription = {
  texture: ArchiveThmTexture;
  textureType: ArchiveThmTextureType;
  bump: ArchiveThmBump | null;
  detail: ArchiveThmDetail | null;
  /** Normal map that the bump generator uses instead of deriving one, absent when the file names none. */
  externalNormalMap: ArchiveReference | null;
  material: ArchiveThmMaterial | null;
  parameters: ArchiveThmParameters | null;
  /** Mip level the converter starts fading from, `fade_delay` (`ETextureParams.h:88`). */
  fadeDelay: number | null;
  file: ArchiveThmFile;
};

/** Detail texture of a texture descriptor, `THM_CHUNK_DETAIL_EXT`. */
export type ArchiveThmDetail = {
  scale: number | null;
  /** Detail texture, absent when the chunk names none. */
  texture: ArchiveReference | null;
  /** SDK names of the flags that enable the detail texture. */
  enabledBy: Array<string>;
};

/** Technical facts of a descriptor file: its version, kind, thumbnail and unread chunks. */
export type ArchiveThmFile = {
  version: number | null;
  /** Whether `ETextureThumbnail::Load` accepts the version. */
  isSupportedVersion: boolean;
  /** Kind of asset the thumbnail belongs to; `1` is a texture, the only kind this describer reads. */
  thumbnailType: number | null;
  thumbnail: ArchiveThmThumbnail | null;
  /** Ids of the chunks the reader did not take into a field, in reading order. */
  extraChunks: Array<number>;
  /** Ids of the chunks with bytes past their fields, which no engine reads, in reading order. */
  trailingChunks: Array<number>;
};

/** One flag of the texture parameters. */
export type ArchiveThmFlag = {
  /** SDK name of the flag. */
  label: string;
  isSet: boolean;
};

/** Shading declaration of a texture descriptor, `THM_CHUNK_MATERIAL`. */
export type ArchiveThmMaterial = {
  /** Names of the two lighting models the surface blends. */
  label: string;
  value: number;
  /** Position between the two models. */
  weight: number | null;
};

/** Conversion parameters of a texture descriptor, `THM_CHUNK_TEXTUREPARAM`. */
export type ArchiveThmParameters = {
  formatLabel: string;
  format: number;
  mipFilterLabel: string;
  mipFilter: number;
  borderColor: number;
  fadeColor: number;
  fadeAmount: number;
  width: number;
  height: number;
  /** Every flag the SDK names, set or not, in bit order. */
  flags: Array<ArchiveThmFlag>;
  /** Bits of the flag word without an SDK name. */
  unnamedFlags: number;
};

/** Texture beside a descriptor. */
export type ArchiveThmTexture = {
  /** `.dds` file beside the descriptor, found by the descriptor's own path. */
  reference: ArchiveReference;
  /** Shape from the header of that file, absent when it was not found or its header does not parse. */
  shape: AssetTextureShape | null;
  /** Size the descriptor declares, present only when it differs from the file's. */
  declared: ArchiveThmDeclaredSize | null;
};

/** Kind of texture a descriptor describes, `STextureParams::ETType`. */
export type ArchiveThmTextureType = {
  /** Engine token of the kind, or its number when the SDK does not name it. */
  label: string;
  value: number;
  /** Whether `CTextureDescrMngr::LoadTHM` reads the bump, detail and material of this kind. */
  isReadByEngine: boolean;
  /** Whether the file declares the kind, rather than the engine's zero default applying. */
  isDeclared: boolean;
};

/** Preview picture of a texture descriptor, `THM_CHUNK_DATA`. */
export type ArchiveThmThumbnail = {
  /** Whether the payload is the engine's own compressed stream, as in every known file. */
  isCompressed: boolean;
  size: number;
};

/** Source of the mount plan that could not be opened, so the search does not cover it. */
export type ArchiveUnreadSource = {
  /** Path of the source. */
  path: string;
  /** Origin in the mount plan, such as an `fsgame.ltx` alias. */
  origin: string;
  /** Reason the source could not be opened. */
  reason: string;
};

/** Mounted world open in the explorer: an installation, or any tree read as the engine reads it. */
export type ArchiveWorld = {
  /** Labels of the searched sources, highest priority first. */
  mounts: Array<string>;
  /** Winning entries, one per engine path, ordered by that path. */
  files: Array<ArchiveWorldEntry>;
  /** Total size of the winning entries unpacked, in bytes. Overridden copies are not counted. */
  sizeReal: number;
  /** Number of engine paths this world holds in more than one copy. */
  shadowedCount: number;
  /** Total size of the overridden copies unpacked, in bytes. */
  shadowedSizeReal: number;
};

/** One file of a mounted world. */
export type ArchiveWorldEntry = {
  /** Engine path, in lower case with backslashes. Every read of this world uses it. */
  name: string;
  /** Location of the winning copy: a file on disk, or an entry of a volume. */
  container: XrayAssetContainer;
  /** Unpacked size in bytes. */
  sizeReal: number;
  /** Copies of this engine path that no lookup reaches, in mount priority order after the winner. */
  shadowed: Array<ArchiveShadowedCopy>;
};

/** Request to extract a directory of the open subject. */
export type ArchivesExtractRequest = {
  sessionId: SessionId;
  /** Directory inside the opened tree to extract; an empty prefix extracts everything. */
  prefix: string;
  /** Directory to write the contents into. */
  destination: string;
  /** Whether existing files may be replaced; otherwise the run refuses before writing. */
  isForced: boolean;
};

/** Request to pack a tree into archive volumes. */
export type ArchivesPackRequest = {
  /** Packing configuration, with the source and the output. */
  config: ArchivePackConfig;
  /** Whether an existing output may be overwritten. */
  isForced: boolean;
};

/** Request to compare two trees or to publish their difference as a patch. */
export type ArchivesPatchRequest = {
  /** Patching configuration, with the compared trees and the output. */
  config: ArchivePatchConfig;
  /** Whether an existing output may be overwritten. A comparison ignores it, because it writes nothing. */
  isForced: boolean;
  /** Whether to compare payloads byte by byte when their checksums match. */
  isVerifyingPayload: boolean;
};

/** Request to unpack archives into a directory. */
export type ArchivesUnpackRequest = {
  /** Archive or directory of archives to read. */
  from: string;
  /** Directory to write the contents into. */
  destination: string;
  /** Whether existing files may be replaced; otherwise the run refuses before writing. */
  isForced: boolean;
};

/** Stream header and X-Ray parameters of a sound. */
export type AudioDescriptor = {
  /** Number of channels, absent when the bytes have no readable stream header. */
  channels: number | null;
  /** Sample rate in hertz, absent when the bytes have no readable stream header. */
  sampleRate: number | null;
  /** Absent for a sound without a recognized X-Ray comment, for which the engine uses its defaults. */
  parameters: AudioSourceParameters | null;
};

/** X-Ray source parameters from the first vorbis comment of a sound. */
export type AudioSourceParameters = {
  minDistance: number | null;
  maxDistance: number | null;
  baseVolume: number | null;
  gameType: number;
  maxAiDistance: number | null;
};

/** Shape and media type of a picture that the webview draws itself. */
export type ImageDescriptor = {
  /** Absent when the bytes have no header of a known picture format. */
  shape: ImageShape | null;
  /** Media type to serve the bytes as, taken from the file extension. */
  mediaType: string;
};
