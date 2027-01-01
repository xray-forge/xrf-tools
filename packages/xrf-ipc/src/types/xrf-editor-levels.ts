// Auto-generated rust bindings. Do not edit it manually.

import { LevelCompileReport } from "#/types/xray-level-compiler";
import { LevelBuildReport, LevelDecompileReport } from "#/types/xray-level-rawdata";
import { XrayEngineChoice } from "#/types/xrf-engine-target";
import { JobOutcome } from "#/types/xrf-job";
import { LevelMapDdsSettings, LevelMapPlan, LevelMapRequest } from "#/types/xrf-level-map-renderer";
import { LevelObjectKind } from "#/types/xrf-level-presentation";
import { LevelMapArea, LevelSource, UnreadableLevelFile } from "#/types/xrf-level-source";
import { Vector2d, Vector3d } from "#/types/xrf-math";
import {
  RenderHelperIcon,
  RenderScreenshot,
  RenderSequenceCapture,
  RenderViewportId,
} from "#/types/xrf-renderer-contract";
import { XrayRoots } from "#/types/xrf-vfs";
import { VisualBounds } from "#/types/xrf-visual";

/** Building a Level Editor scene into a level directory. */
export const LEVELS_JOB_BUILD = "levels.build" as const;

/** Capturing a level map in a viewport, tile by tile. */
export const LEVELS_JOB_CAPTURE_MAP = "levels.capture-map" as const;

/** Decompiling a compiled level into a Level Editor scene. */
export const LEVELS_JOB_DECOMPILE = "levels.decompile" as const;

/** Change event name for stale binary tool counts. */
export const SCENE_BINARY_TOOLS_PART = "sceneBinaryTools" as const;

/** Change event name for stale drawn scene objects. */
export const SCENE_DRAWN_OBJECTS_PART = "sceneDrawnObjects" as const;

/** Change event name for a stale scene draw description. */
export const SCENE_DRAW_PART = "sceneDraw" as const;

/** Change event name for stale scene helpers. */
export const SCENE_HELPERS_PART = "sceneHelpers" as const;

/**
 * Every tool whose objects the editor draws a helper for, in the editor's tool order.
 *
 * Colours follow the level viewer's kind table: spawn points as its characters, ways as its patrols, shapes as its
 * restrictors, and lights, sounds, particles and fog volumes as their own. Glows are amber and portals pale green,
 * which no other kind uses.
 */
export const SCENE_HELPER_TOOLS: Array<SceneHelperToolEntry> = [
  { color: "#ffb74d", drawDistance: 150.0, icon: null, isHelpedByDefault: true, kind: 1, tool: "glow" },
  { color: "#fff3c4", drawDistance: 200.0, icon: "light", isHelpedByDefault: true, kind: 3, tool: "light" },
  { color: "#2196f3", drawDistance: 250.0, icon: null, isHelpedByDefault: true, kind: 4, tool: "shape" },
  { color: "#80deea", drawDistance: 150.0, icon: "sound", isHelpedByDefault: true, kind: 5, tool: "sound_src" },
  { color: "#e040fb", drawDistance: 300.0, icon: "spawnPoint", isHelpedByDefault: true, kind: 6, tool: "spawn" },
  { color: "#ffeb3b", drawDistance: 250.0, icon: "patrolPoint", isHelpedByDefault: true, kind: 7, tool: "way" },
  { color: "#aed581", drawDistance: 250.0, icon: null, isHelpedByDefault: true, kind: 9, tool: "portal" },
  { color: "#4dd0e1", drawDistance: 150.0, icon: null, isHelpedByDefault: true, kind: 10, tool: "sound_env" },
  { color: "#b39ddb", drawDistance: 150.0, icon: "particles", isHelpedByDefault: true, kind: 11, tool: "ps" },
  { color: "#9575cd", drawDistance: 150.0, icon: null, isHelpedByDefault: true, kind: 15, tool: "fog_volume" },
];

/** Change event name for stale scene objects. */
export const SCENE_OBJECTS_PART = "sceneObjects" as const;

/**
 * Bit of a scene render id, above the tool bits, that marks the model of an object's collision surfaces.
 *
 * The renderer holds one model per spawn object, so each model needs an id.
 */
export const SCENE_RENDER_COLLISION_BIT: number = 2147483648;

/** Bit of a scene render id, above the tool bits, that marks the model of an object's editor-only surfaces. */
export const SCENE_RENDER_EDITOR_BIT: number = 1073741824;

/**
 * Number of low bits of a scene render id that hold the object's index in its tool; the bits above hold the tool's
 * position in the editor's order.
 */
export const SCENE_RENDER_INDEX_BITS: number = 24;

/**
 * Every tool in the editor's order, indexed by the tool bits of a scene render id.
 *
 * Only the page reads it; the backend takes a tool's position from its variant.
 */
export const SCENE_RENDER_TOOLS: Array<SceneToolKind> = [
  "group",
  "glow",
  "scene_object",
  "light",
  "shape",
  "sound_src",
  "spawn",
  "way",
  "sector",
  "portal",
  "sound_env",
  "ps",
  "detail_object",
  "ai_map",
  "wallmark",
  "fog_volume",
];

/** Change event name for stale spawn models. */
export const SCENE_SPAWN_MODELS_PART = "sceneSpawnModels" as const;

/** Change event name for stale spawn visuals. */
export const SCENE_SPAWN_VISUALS_PART = "sceneSpawnVisuals" as const;

/** Outcome of a scene's build and optional compile, with the report of each that finished. */
export type LevelBuildResult = {
  outcome: JobOutcome;
  report: LevelBuildReport | null;
  compile: LevelCompileReport | null;
};

/** Outcome of decompiling a level into a scene, with its report once completed. */
export type LevelDecompileResult = {
  outcome: JobOutcome;
  report: LevelDecompileReport | null;
};

/** Request to open a compiled level. */
export type LevelOpenRequest = {
  source: LevelSource;
  /** Roots searched for the level and its textures. */
  roots: XrayRoots;
  /** Whether the game's configs resolve with the extended engine's DLTX patch dialect. */
  isDltx: boolean;
  /** Engine the game's configs, weather included, are read as, detected on `auto`. */
  engine: XrayEngineChoice;
};

/** Annotations drawn over a level map and written beside it. */
export type MapAnnotationsWriteOutcome = {
  svg: string;
  /** Files of the level whose objects are asked for and not drawn, as they do not read. */
  unreadable: Array<UnreadableLevelFile>;
};

/**
 * Request to draw annotations over a level map's PNG at `path` and write them beside it as an SVG.
 *
 * `area` is the ground the map covers, `kinds` the object kinds drawn, and `is_labelled` names every object.
 */
export type MapAnnotationsWriteRequest = {
  path: string;
  area: LevelMapArea;
  kinds: Array<LevelObjectKind>;
  isLabelled: boolean;
};

/** Request to capture a level map in a viewport into a PNG at `path`. */
export type MapCaptureRequest = {
  viewport: RenderViewportId;
  map: LevelMapRequest;
  path: string;
};

/** Use of the annotations SVG beside a capture in the map's export. */
export enum EMapExportAnnotations {
  /** Drawn over the map. */
  OVER = "over",
  /** Without the map, on a transparent background. */
  ALONE = "alone",
}

/** Every `EMapExportAnnotations` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type MapExportAnnotations = `${EMapExportAnnotations}`;

/** Every `kind` the `MapExportFormat` union is told apart by, so a switch or a comparison names one. */
export enum EMapExportFormat {
  PNG = "png",
  TGA = "tga",
  SVG = "svg",
  DDS = "dds",
}

/**
 * Level map export format: a PNG, an uncompressed TGA as `CDemoRecord` writes, a DDS as the game loads maps, or an SVG
 * of the annotations alone.
 */
export type MapExportFormat =
  | { kind: "png" }
  | { kind: "tga" }
  | { kind: "svg" }
  | ({
      kind: "dds";
    } & LevelMapDdsSettings);

/** Size of an exported level map, in pixels; the capture's size for an SVG. */
export type MapExportOutcome = {
  width: number;
  height: number;
};

/** Request to export a level map capture in another format or size. */
export type MapExportRequest = {
  /** PNG of the capture in the screenshots directory, with coverage in alpha. */
  path: string;
  target: string;
  format: MapExportFormat;
  /** Longer side in pixels, limited to the capture's; the shorter keeps the capture's aspect. */
  longSide: number;
  /** Colour the map is laid over, making it opaque; absent to keep the coverage in alpha. */
  backdrop: [number, number, number] | null;
  /** Use of the annotations; absent for the map alone. */
  annotations: MapExportAnnotations | null;
};

/** Plan of a level map, with the supersampling of its size, which a request that describes no map has too. */
export type MapPlanOutcome = {
  /** Plan of the map, absent for a request that describes none. */
  plan: LevelMapPlan | null;
  /** Supersampling factor requested, or the default of the size. */
  supersampling: number;
  /** Factors that every GPU can draw at the size, lowest first. */
  supersamplings: Array<number>;
};

/** Whether this machine can record a viewport, and the reason when it cannot, such as a missing Media Foundation. */
export type RecordingAvailability = {
  isAvailable: boolean;
  reason: string | null;
};

/**
 * Summary of a written recording: its file, duration in seconds, frames, dropped frames and sound blocks, size, and
 * the name of the H.264 encoder.
 */
export type RecordingOutcome = {
  file: string;
  duration: number | null;
  frames: number;
  droppedFrames: number;
  droppedSound: number;
  width: number;
  height: number;
  encoder: string;
};

/**
 * Progress of a running recording, sent a few times a second.
 *
 * It has the seconds and frames written since the first frame, and the frames and sound blocks dropped when the
 * recorder fell behind. `ended` is the reason when the recording ends by itself.
 */
export type RecordingProgress = {
  elapsed: number | null;
  frames: number;
  droppedFrames: number;
  droppedSound: number;
  ended: string | null;
};

/** Every `tool` the `SceneBinaryToolDescription` union is told apart by, so a switch or a comparison names one. */
export enum ESceneBinaryToolDescription {
  /** AI map nodes of `ai_map.part`. */
  AI_MAP = "ai_map",
  /** Detail objects of `detail_object.part`, and the grid slots that plant them. */
  DETAIL_OBJECT = "detail_object",
  /** Wall marks of `wallmark.part`, in slots of one shader and texture each. */
  WALLMARK = "wallmark",
}

/** Counts of one binary tool's contents, tagged `tool` with the tool's part file name. */
export type SceneBinaryToolDescription =
  /** AI map nodes of `ai_map.part`. */
  | { tool: "ai_map"; nodes: number }
  /** Detail objects of `detail_object.part`, and the grid slots that plant them. */
  | { tool: "detail_object"; objects: number; slots: number }
  /** Wall marks of `wallmark.part`, in slots of one shader and texture each. */
  | { tool: "wallmark"; slots: number; marks: number };

/** Counts of a scene's binary tools, and a finding for each that did not read. */
export type SceneBinaryToolsDescription = {
  /** Binary tools that read, in the editor's tool order. */
  tools: Array<SceneBinaryToolDescription>;
  /** Findings of the binary tools that did not read, which [`Self::tools`] leaves out. */
  findings: Array<SceneFinding>;
};

/** Weld, smooth and bake settings of the scene's `[build_params]`, without its reserved fields. */
export type SceneBuildParamsDescription = {
  /** Largest angle between two faces' normals that still smooths them, in degrees. */
  smoothAngle: number | null;
  /** Distance within which the compiler welds vertices, in metres. */
  weldDistance: number | null;
  lightPixelPerMeter: number | null;
  lightJitterSamples: number;
  lightQuality: number;
};

/** Level Editor camera saved with the scene, in the scene's own space. */
export type SceneCameraDescription = {
  position: Vector3d;
  /** Heading, pitch and bank, in radians. */
  rotation: Vector3d;
};

/** Extent of a drawn scene, and a finding for each scene object not drawn. */
export type SceneDrawDescription = {
  /** Extent of the drawn objects' placed mesh boxes, in renderer space; absent when the scene draws no object. */
  bounds: VisualBounds | null;
  /** Scene objects not drawn, in scene object order. */
  findings: Array<SceneDrawFinding>;
};

/** Scene object that is not drawn, and the reason. */
export type SceneDrawFinding = {
  /** Id of the scene object. */
  object: SceneObjectId;
  /** Library object it places: a path under the objects roots, without its extension. */
  reference: string;
  kind: SceneDrawFindingKind;
  message: string;
};

/** Reason a scene object is not drawn. */
export enum ESceneDrawFindingKind {
  /** Reference names no `.object` in the scene's objects roots. */
  MISSING = "missing",
  /** The `.object` was found but does not read. */
  UNREADABLE = "unreadable",
}

/** Every `ESceneDrawFindingKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type SceneDrawFindingKind = `${ESceneDrawFindingKind}`;

/** Part or object the Level Editor would skip or refuse; it never stops the scene from opening. */
export type SceneFinding = {
  kind: SceneFindingKind;
  /** Tool it belongs to, by the name of its part files: `scene_object`, `spawn`, `ai_map` and the rest. */
  tool: string;
  /** Part file it was found in, `<tool>.part` or a numbered one; absent when it is about the tool's objects as a whole. */
  file: string | null;
  message: string;
};

/**
 * Reason the Level Editor would skip or refuse one part of a scene it still opens.
 *
 * A part carrying another scene's GUID is not listed here, because it refuses the whole scene.
 */
export enum ESceneFindingKind {
  /** File does not read as a part, or its content does not read as its tool's. */
  UNREADABLE = "unreadable",
  /** Tool version in the part's `[main]` is not the one its tool reads. */
  WRONG_VERSION = "wrongVersion",
  /** Part is saved as another tool's class, or holds an object of another class. */
  FOREIGN_CLASS = "foreignClass",
}

/** Every `ESceneFindingKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type SceneFindingKind = `${ESceneFindingKind}`;

/**
 * Game data a scene's textures and shaders are found in; without any, the scene still draws, with its textures
 * missing.
 */
export type SceneGameData = {
  /** Roots searched for textures and shaders, in search order; empty for a scene with no game data. */
  roots: XrayRoots;
  /** Whether the game's configs resolve with the extended engine's DLTX patch dialect. */
  isDltx: boolean;
  /** Engine the game's configs are read as, detected on `auto`. */
  engine: XrayEngineChoice;
};

/** Number of a tool's objects marked by a helper in a scene, including spawn points drawn only as their model. */
export type SceneHelperToolCount = {
  tool: SceneToolKind;
  count: number;
};

/** Row of the scene's helper table: the colour, icon, draw distance and switch of one tool's helpers. */
export type SceneHelperToolEntry = {
  tool: SceneToolKind;
  /**
   * Bit of `RenderHelperOptions::kinds` that switches the tool's helpers: the tool's position in the editor's tool
   * order, which also leads each helper's id.
   */
  kind: number;
  /** Colour of the helpers, as `#rrggbb` in sRGB. */
  color: string;
  /** Icon of the objects without a shape; absent for a tool whose every object has a shape. */
  icon: RenderHelperIcon | null;
  /** Distance from the camera past which the helpers fade out, in metres. */
  drawDistance: number | null;
  /** Whether the helpers draw until switched off. */
  isHelpedByDefault: boolean;
};

/** Extent and counts of a scene's helpers, and the spawn points drawn as models. */
export type SceneHelpersDescription = {
  /**
   * Extent of every helper's shapes and icons and of each spawn model's position, in renderer space; absent when the
   * scene draws no helper and no spawn model.
   */
  bounds: VisualBounds | null;
  /** Tools helping at least one object, in the editor's tool order; spawn points drawn as models count. */
  tools: Array<SceneHelperToolCount>;
  /** Spawn points whose entity's model was found, in spawn point order. */
  spawnModels: Array<SceneSpawnModelDescription>;
};

/** Every `kind` the `SceneLightType` union is told apart by, so a switch or a comparison names one. */
export enum ESceneLightType {
  /** `ltPoint`, the only type the build exports. */
  POINT = "point",
  /** `ltSpot`. */
  SPOT = "spot",
  /** `ltDirect`. */
  DIRECTIONAL = "directional",
  /** Type the editor has no name for, kept as the saved number. */
  UNKNOWN = "unknown",
}

/** Light type, `ELight::EType`. */
export type SceneLightType =
  /** `ltPoint`, the only type the build exports. */
  | { kind: "point" }
  /** `ltSpot`. */
  | { kind: "spot" }
  /** `ltDirect`. */
  | { kind: "directional" }
  /** Type the editor has no name for, kept as the saved number. */
  | { kind: "unknown"; value: number };

/** Object of a scene's object tool, with all its properties. */
export type SceneObjectDescription = {
  id: SceneObjectId;
  /** Name, unique within the scene. */
  name: string;
  /** Name of its group; absent for an object of its tool's own part. */
  group: string | null;
  /** `co_flags`: motion, grouping and the editor's other states. */
  flags: number;
  transform: SceneObjectTransform;
  properties: SceneObjectProperties;
};

/**
 * Id of a scene object, valid until its scene is read again: its tool, and its index in the tool's objects in editor
 * load order, group members first.
 */
export type SceneObjectId = {
  tool: SceneToolKind;
  index: number;
};

/**
 * Row of the outliner: an object's name, group and the text its filter searches.
 *
 * Its tool and its index in the tool's objects form its `SceneObjectId`, which queries the full
 * `SceneObjectDescription`.
 */
export type SceneObjectOutline = {
  /** Name, unique within the scene. */
  name: string;
  /** Name of its group; absent for an object of its tool's own part. */
  group: string | null;
  /**
   * Library object of a scene object, effect of a particle or section of a spawned entity, searched beside the name;
   * absent for any other kind.
   */
  placed: string | null;
};

/** Every `kind` the `SceneObjectProperties` union is told apart by, so a switch or a comparison names one. */
export enum ESceneObjectProperties {
  /** Placed library object, `scene_object.part`. */
  SCENE_OBJECT = "sceneObject",
  /** Meshes the renderer culls together, `sector.part`. */
  SECTOR = "sector",
  /** Polygon through which one sector is seen from another, `portal.part`. */
  PORTAL = "portal",
  /** Light, `light.part`. */
  LIGHT = "light",
  /** Light flare, `glow.part`. */
  GLOW = "glow",
  /** Spawn point, `spawn.part`, with an attached shape when its entity needs a volume. */
  SPAWN = "spawn",
  /** Shape placed by the shape tool, `shape.part`. */
  SHAPE = "shape",
  /** Patrol path, `way.part`. */
  WAY = "way",
  /** Placed particle effect, `ps.part`. */
  PARTICLE = "particle",
  /** Placed sound, `sound_src.part`. */
  SOUND_SOURCE = "soundSource",
  /** Reverb volume, `sound_env.part`, whose first box splits the inner environment from the outer. */
  SOUND_ENVIRONMENT = "soundEnvironment",
  /** Volumetric fog, `fog_volume.part`. */
  FOG_VOLUME = "fogVolume",
  /** Group, `group.part`, whose members are described under their own tools. */
  GROUP = "group",
}

/** Properties of one kind of scene object, beyond its name and transform; one variant per object tool. */
export type SceneObjectProperties =
  /** Placed library object, `scene_object.part`. */
  | {
      kind: "sceneObject";
      /** `.object` it places: a path below the objects roots, without its extension. */
      reference: string;
      flags: number;
      /** Whether the `.object` was found in the scene's objects roots. */
      isFound: boolean;
    }
  /** Meshes the renderer culls together, `sector.part`. */
  | {
      kind: "sector";
      /** Colour in the editor: red, green, blue and alpha bytes. */
      color: [number, number, number, number];
      /** Whether the sector takes everything no other sector holds. */
      isDefault: boolean;
      /** Level map index the sector switches to; absent when it switches to none. */
      mapIndex: number | null;
      items: Array<SceneSectorItem>;
    }
  /** Polygon through which one sector is seen from another, `portal.part`. */
  | {
      kind: "portal";
      sectorFront: string;
      sectorBack: string;
      /** Corners in world space, in order. */
      vertices: Array<Vector3d>;
    }
  /** Light, `light.part`. */
  | {
      kind: "light";
      lightType: SceneLightType;
      /** Red, green, blue and alpha, before `brightness` multiplies them. */
      color: [number | null, number | null, number | null, number | null];
      brightness: number | null;
      range: number | null;
      attenuation: [number | null, number | null, number | null];
      /** Cone angle of a spot light, in radians. */
      cone: number | null;
      virtualSize: number | null;
      isUsedInD3d: boolean;
      /** Flags for baking, lighting at run time and the editor's other bits, without the fuzzy one. */
      flags: number;
      /** Index of the light's control in the light tool's controls. */
      control: number;
      /** Light animation it plays, empty for none. */
      animation: string;
      falloffTexture: string;
      /** Points a fuzzy point light spreads over, in its own space; empty for any other light. */
      fuzzyPoints: Array<Vector3d>;
    }
  /** Light flare, `glow.part`. */
  | { kind: "glow"; radius: number | null; shader: string; texture: string; flags: number }
  /** Spawn point, `spawn.part`, with an attached shape when its entity needs a volume. */
  | { kind: "spawn"; spawn: SceneSpawnKind; attached: SceneShape | null }
  /** Shape placed by the shape tool, `shape.part`. */
  | { kind: "shape"; shape: SceneShape }
  /** Patrol path, `way.part`. */
  | { kind: "way"; wayType: SceneWayType; points: Array<SceneWayPoint> }
  /** Placed particle effect, `ps.part`. */
  | {
      kind: "particle";
      /** Effect it plays, a definition of `particles.xr`. */
      reference: string;
      /** Game modes it plays in, one bit each. */
      gameTypes: number;
    }
  /** Placed sound, `sound_src.part`. */
  | {
      kind: "soundSource";
      /** Sound it plays: a path below the game's sounds, without its extension. */
      sound: string;
      flags: number;
      /** Position of the sound, which the object's transform does not move. */
      position: Vector3d;
      volume: number | null;
      frequency: number | null;
      minDistance: number | null;
      maxDistance: number | null;
      maxAiDistance: number | null;
      /** Pause between playings, in seconds. */
      randomPause: Vector2d;
      /** Hours of the game's day it plays in, in seconds from midnight. */
      activeTime: Vector2d;
      /** Duration of one playing, in seconds. */
      playTime: Vector2d;
    }
  /** Reverb volume, `sound_env.part`, whose first box splits the inner environment from the outer. */
  | { kind: "soundEnvironment"; shape: SceneShape; inner: string; outer: string }
  /** Volumetric fog, `fog_volume.part`. */
  | {
      kind: "fogVolume";
      shape: SceneShape;
      /** Profile of an emitter; absent for an occlusion volume. */
      profile: string | null;
      /** Number shared by the volumes that export together; absent for an ungrouped volume. */
      group: number | null;
    }
  /** Group, `group.part`, whose members are described under their own tools. */
  | {
      kind: "group";
      /** Number of described objects that name this group. */
      members: number;
    };

/**
 * Object tool of a scene and its outliner rows in editor load order, so a row's position is its
 * `SceneObjectId::index`.
 */
export type SceneObjectToolOutline = {
  tool: SceneToolKind;
  objects: Array<SceneObjectOutline>;
};

/** Position, rotation and scale of a scene object as the editor stores them, in the scene's own space. */
export type SceneObjectTransform = {
  position: Vector3d;
  /** Angles about `x`, `y` and `z`, in radians. */
  rotation: Vector3d;
  scale: Vector3d;
};

/** Outliner rows of a scene's object tools, small enough to send at once for a scene of any size. */
export type SceneObjectsOutline = {
  /** Tools whose objects read, in the editor's tool order. */
  tools: Array<SceneObjectToolOutline>;
  /** Findings of the tools whose objects, or whose own part alone, did not read. */
  findings: Array<SceneFinding>;
};

/** Request to open a Level Editor scene. */
export type SceneOpenRequest = {
  source: SceneSource;
  /**
   * Directories searched for the scene objects' `.object` files, in search order. By default, `objects` beside the
   * directory holding the `.level`.
   */
  objectsRoots: Array<string> | null;
  /**
   * Roots searched for textures and shaders. By default, `gamedata` beside the `rawdata` holding the scene's `levels`,
   * or no game data when it does not exist.
   */
  gameRoots: XrayRoots | null;
  /** Whether the game's configs resolve with the extended engine's DLTX patch dialect. */
  isDltx: boolean;
  /** Engine the game's configs are read as, detected on `auto`. */
  engine: XrayEngineChoice;
};

/** Part file of a scene's tool, including one the editor skips. */
export type ScenePartFileDescription = {
  /** File name: `<tool>.part`, or a numbered one after it. */
  name: string;
  /** File size in bytes. */
  size: number;
  /** GUID of the scene the file was saved for, as `g0:g1`; absent for a file that does not read as a part. */
  guid: string | null;
};

/** Mesh held by a sector: the scene object's name and the name of one of its meshes. */
export type SceneSectorItem = {
  object: string;
  mesh: string;
};

/** Volume of a shape, made of spheres and boxes, and its usage. */
export type SceneShape = {
  usage: SceneShapeUsage;
  elements: Array<SceneShapeElement>;
};

/** Every `kind` the `SceneShapeElement` union is told apart by, so a switch or a comparison names one. */
export enum ESceneShapeElement {
  SPHERE = "sphere",
  /** Unit box, `-0.5` to `0.5` on each axis, placed by its axes and translation. */
  BOX = "box",
}

/** Element of a shape, in its object's own space. */
export type SceneShapeElement =
  | { kind: "sphere"; center: Vector3d; radius: number | null }
  /** Unit box, `-0.5` to `0.5` on each axis, placed by its axes and translation. */
  | { kind: "box"; xAxis: Vector3d; yAxis: Vector3d; zAxis: Vector3d; translation: Vector3d };

/** Every `kind` the `SceneShapeUsage` union is told apart by, so a switch or a comparison names one. */
export enum ESceneShapeUsage {
  /** `eShapeCommon`. */
  COMMON = "common",
  /** `eShapeLevelBound`, the box the build takes for the level's map. */
  LEVEL_BOUND = "levelBound",
  /** Usage the editor has no name for, kept as the saved number. */
  UNKNOWN = "unknown",
}

/** Usage of a shape, `eShapeUsage`. */
export type SceneShapeUsage =
  /** `eShapeCommon`. */
  | { kind: "common" }
  /** `eShapeLevelBound`, the box the build takes for the level's map. */
  | { kind: "levelBound" }
  /** Usage the editor has no name for, kept as the saved number. */
  | { kind: "unknown"; value: number };

/**
 * Level Editor scene's `.level` on disk, searched from the directory holding it, so a scene opens from any location.
 *
 * Its parts are in the directory beside it that has the same name.
 */
export type SceneSource = {
  /** Filesystem path of the `.level` file. */
  path: string;
};

/**
 * Field of a spawned entity's packet as saved in `[object_N_spawndata]`, where values, custom data included, are
 * numbered in write order.
 */
export type SceneSpawnField = {
  key: string;
  /** Value as the scene stores it. */
  value: string;
};

/** Every `kind` the `SceneSpawnKind` union is told apart by, so a switch or a comparison names one. */
export enum ESceneSpawnKind {
  /** Respawn position of a multiplayer team, artefact or item. */
  RESPAWN_POINT = "respawnPoint",
  /** Local override of the weather. */
  ENVIRONMENT_MODIFIER = "environmentModifier",
  /** Server entity. */
  ENTITY = "entity",
}

/** Kind of a spawn point, with its properties. */
export type SceneSpawnKind =
  /** Respawn position of a multiplayer team, artefact or item. */
  | {
      kind: "respawnPoint";
      team: number;
      /** Type of the respawn point: actor, artefact or item. */
      pointType: number;
      /** Game modes it is used in, one bit each. */
      gameTypes: number;
      /** Item preset named by an item spawn. */
      profile: string;
    }
  /** Local override of the weather. */
  | {
      kind: "environmentModifier";
      radius: number | null;
      power: number | null;
      viewDistance: number | null;
      /** Fog colour; every colour here is a packed `0xAARRGGBB` word. */
      fogColor: number;
      fogDensity: number | null;
      ambientColor: number;
      skyColor: number;
      hemiColor: number;
      /** Values the engine mixes in, one bit each. */
      flags: number;
    }
  /** Server entity. */
  | {
      kind: "entity";
      /** Section the entity is created from. */
      section: string;
      /** Whether the entity respawns in multiplayer, `fl`. */
      flags: number;
      /** Fields of the entity's packet, in saved order. */
      data: Array<SceneSpawnField>;
    };

/**
 * Spawn point with its entity's model: the object, and the renderer's name for the model, which its load failures
 * carry.
 */
export type SceneSpawnModelDescription = {
  object: SceneObjectId;
  model: string;
};

/** Tool with part files beside the scene. */
export type SceneToolDescription = {
  /** Tool name, which also names its files: `scene_object`, `spawn`, `ai_map` and the rest. */
  name: string;
  /** Editor tool of that name; absent for a tool the editor does not save. */
  kind: SceneToolKind | null;
  /** Format of the tool's part; absent for an unknown tool whose files do not read. */
  format: SceneToolFormat | null;
  /** Total size of the tool's files, in bytes. */
  size: number;
  /** Files in the editor's read order, including those it skips. */
  files: Array<ScenePartFileDescription>;
};

/** Format of a tool's part: text with a section per object, or chunks with the tool's own stream. */
export enum ESceneToolFormat {
  /** Text part of an object tool: scene objects, sectors, spawn points, groups and the rest. */
  OBJECT = "object",
  /** Binary part: the AI map, the detail objects and the wall marks. */
  BINARY = "binary",
}

/** Every `ESceneToolFormat` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type SceneToolFormat = `${ESceneToolFormat}`;

/**
 * Level Editor tool, named by its part files.
 *
 * Variants follow the editor's class ids (`ObjClassID`), the order it lists its tools in. Each crosses IPC as its part
 * file name, set per variant because no case convention spells `ps` or `sound_src`.
 */
export enum ESceneToolKind {
  /** Groups of other tools' objects, `OBJCLASS_GROUP`. */
  GROUP = "group",
  /** Light flares, `OBJCLASS_GLOW`. */
  GLOW = "glow",
  /** Placed library objects, `OBJCLASS_SCENEOBJECT`. */
  SCENE_OBJECT = "scene_object",
  /** Lights, `OBJCLASS_LIGHT`. */
  LIGHT = "light",
  /** Shapes, `OBJCLASS_SHAPE`. */
  SHAPE = "shape",
  /** Placed sounds, `OBJCLASS_SOUND_SRC`. */
  SOUND_SOURCE = "sound_src",
  /** Spawn points, `OBJCLASS_SPAWNPOINT`. */
  SPAWN = "spawn",
  /** Patrol paths, `OBJCLASS_WAY`. */
  WAY = "way",
  /** Sectors, `OBJCLASS_SECTOR`. */
  SECTOR = "sector",
  /** Portals, `OBJCLASS_PORTAL`. */
  PORTAL = "portal",
  /** Reverb volumes, `OBJCLASS_SOUND_ENV`. */
  SOUND_ENVIRONMENT = "sound_env",
  /** Placed particle effects, `OBJCLASS_PS`. */
  PARTICLE = "ps",
  /** Detail objects, `OBJCLASS_DO`. */
  DETAIL_OBJECT = "detail_object",
  /** AI map, `OBJCLASS_AIMAP`. */
  AI_MAP = "ai_map",
  /** Wall marks, `OBJCLASS_WM`. */
  WALLMARK = "wallmark",
  /** Fog volumes, `OBJCLASS_FOG_VOL`. */
  FOG_VOLUME = "fog_volume",
}

/** Every `ESceneToolKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type SceneToolKind = `${ESceneToolKind}`;

/** Link from one point of a way to another. */
export type SceneWayLink = {
  /** Index of the target in the way's points. */
  to: number;
  probability: number | null;
};

/** Point of a way, with the links leading from it. */
export type SceneWayPoint = {
  name: string;
  position: Vector3d;
  /** Thirty-two flags whose meaning the scripts define. */
  flags: number;
  /** Links in the editor's order. */
  links: Array<SceneWayLink>;
};

/** Every `kind` the `SceneWayType` union is told apart by, so a switch or a comparison names one. */
export enum ESceneWayType {
  /** `wtPatrolPath`, every way the editor makes. */
  PATROL_PATH = "patrolPath",
  /** Type the editor has no name for, kept as the saved number. */
  UNKNOWN = "unknown",
}

/** Way type, `EWayType`. */
export type SceneWayType =
  /** `wtPatrolPath`, every way the editor makes. */
  | { kind: "patrolPath" }
  /** Type the editor has no name for, kept as the saved number. */
  | { kind: "unknown"; value: number };

/** Request to capture a viewport as `screenshot` describes, into a PNG of the level viewer's screenshots directory. */
export type ScreenshotSaveRequest = {
  viewport: RenderViewportId;
  path: string;
  screenshot: RenderScreenshot;
};

/**
 * Open scene without its objects: its names, `.level` settings, part files and findings.
 *
 * The tools' objects have queries of their own.
 */
export type SelectedSceneDescription = {
  source: SceneSource;
  /** Name of the `.level`, which also names its part directory. */
  name: string;
  /** Scene GUID, as `g0:g1`, which each of its parts carries. */
  guid: string;
  /** Roots searched for the library objects its scene objects place. */
  objectsRoots: XrayRoots;
  /** Game data its textures and shaders are searched in. */
  game: SceneGameData;
  /** Settings of `[build_params]`; absent when they do not read. */
  buildParams: SceneBuildParamsDescription | null;
  /** Editor camera; absent when `[camera]` does not read. */
  camera: SceneCameraDescription | null;
  /** Tools with part files, in the editor's order, then the tools the editor does not save, by name. */
  tools: Array<SceneToolDescription>;
  /** Findings of the part files the editor would skip or refuse. */
  findings: Array<SceneFinding>;
};

/**
 * Request to capture a sequence in a viewport into the directory `name` of the level viewer's sequences.
 *
 * `has_sound` records the camera's sound as `sound.wav`, and `has_video` writes the frames with that sound as
 * `sequence.mp4`.
 */
export type SequenceCaptureRequest = {
  viewport: RenderViewportId;
  sequence: RenderSequenceCapture;
  name: string;
  hasSound: boolean;
  hasVideo: boolean;
};

/**
 * Summary of a written sequence: its directory, each frame's scene time in seconds in write order, the frame and flags
 * sizes, and its sound and video, if requested.
 */
export type SequenceOutcome = {
  directory: string;
  times: Array<number | null>;
  width: number;
  height: number;
  flagsWidth: number;
  flagsHeight: number;
  sound: SequenceSoundOutcome | null;
  video: SequenceVideoOutcome | null;
};

/**
 * Summary of a sequence's written sound: its file, sample rate and channels, and the sound frame at which each
 * sequence frame starts, in write order.
 */
export type SequenceSoundOutcome = {
  file: string;
  rate: number;
  channels: number;
  offsets: Array<number>;
};

/**
 * Summary of a sequence's written video: its file, frames, duration in seconds, size, and the name of the H.264
 * encoder.
 */
export type SequenceVideoOutcome = {
  file: string;
  frames: number;
  duration: number | null;
  width: number;
  height: number;
  encoder: string;
};
