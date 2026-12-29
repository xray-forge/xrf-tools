// Auto-generated rust bindings. Do not edit it manually.

/** Size limit of the impostor atlas, `level_lods.dds` and `level_lods_nm.dds`. */
export enum ELevelBuildImpostorLimit {
  /** SDK 0.7's limit, 2048 a side or 128 strips of 512 by 64; a level of more is refused. */
  SDK = "sdk",
  /** 4096 a side or 512 strips, as later editors allow; the largest known levels ship 130 to 153 strips. */
  EXTENDED = "extended",
}

/** Every `ELevelBuildImpostorLimit` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelBuildImpostorLimit = `${ELevelBuildImpostorLimit}`;

/** Files [`crate::LevelBuildExporter::build_to_directory`] wrote and removed, with the build's counts and findings. */
export type LevelBuildReport = {
  source: string;
  destination: string;
  /** Each file written, its size and what it replaced. */
  files: Array<LevelExportedFile>;
  /** Files of an earlier build that were removed, by path in the directory. */
  removed: Array<string>;
  /** Counts of `build.prj`, `None` where the build wrote none. */
  geometry: LevelBuildStats | null;
  /** Parts the build left out, with the reasons. */
  findings: Array<LevelSceneFinding>;
};

/**
 * Request to build a scene into a level directory: the game files always, and the level compiler's files where the
 * game material library is named.
 */
export type LevelBuildRequest = {
  /** Main file of the scene, `<name>.level`; its parts are in the directory `<name>` beside it. */
  source: string;
  /** Level directory to write the files into. */
  destination: string;
  /** Objects roots (`$objects$`), searched in order; empty for the default of [`Self::get_objects_roots`]. */
  objects: Array<string>;
  /** Game material library, `gamemtl.xr`; `None` skips the level compiler's files. */
  gameMaterials: string | null;
  /**
   * Textures root (`$game_textures$`) of the details' textures and the impostors' strips; `None` for the default of
   * [`Self::get_textures_root`].
   */
  textures: string | null;
  impostorLimit: LevelBuildImpostorLimit;
  /** Whether the build replaces its files in the directory and removes stale ones, instead of refusing them. */
  isForced: boolean;
};

/** Counts of what a build took from the scene and left out. */
export type LevelBuildStats = {
  /** Static objects whose meshes went into the geometry, without multi-use ones. */
  staticObjects: number;
  /** Dynamic objects and occluders, which give no static geometry. */
  otherObjects: number;
  faces: number;
  /** Faces of occluder, breakable and climbable surfaces, which other files take. */
  skippedFaces: number;
  /** Faces of no area left out of objects and wall marks, and the degenerate and duplicate faces of breakables. */
  invalidFaces: number;
  staticLights: number;
  dynamicLights: number;
  glows: number;
  portals: number;
  occluderPolygons: number;
  soundOccluderPolygons: number;
  /** Multi-use models, each built once. */
  multiUseModels: number;
  /** Placements of the multi-use models. */
  multiUseReferences: number;
  /** Multi-use models with an impostor. */
  impostors: number;
  aiMapNodes: number;
  /** Detail objects the slots plant. */
  detailObjects: number;
  /** Textures merged into the detail atlas. */
  detailTextures: number;
  /** Breakables made of breakable faces. */
  breakableObjects: number;
  /** Ladders made of climbable faces. */
  climbableObjects: number;
  /** Breakable and climbable parts refused. */
  refusedParts: number;
};

/** Summary of the game spawn a decompile read. */
export type LevelDecompileGameSpawn = {
  /** Path as given, such as `../../spawns/all.spawn`. */
  file: string;
  /** Number of its objects taken into the scene; zero where the spawn does not hold the level. */
  objects: number;
  disagreements: number;
  updatePackets: number;
};

/** Counts of the static geometry a decompile wrote. */
export type LevelDecompileGeometry = {
  /** Number of objects written. */
  objects: number;
  /** Counts of the surfaces, `None` where they were not inferred. */
  surfaces: LevelDecompileSurfaces | null;
} & LevelGeometryStats;

/** Report of a decompile into a scene on disk ([`crate::LevelSceneDecompiler::decompile_to_path`]). */
export type LevelDecompileReport = {
  source: string;
  destination: string;
  sidecar: string;
  /** Compiled files the scene came from. */
  sources: Array<string>;
  tools: Array<LevelDecompileReportTool>;
  inferred: Array<LevelSceneInference>;
  /** Items left out of the scene, such as an entity of an unknown class. */
  findings: Array<LevelSceneFinding>;
  /** Game spawn read, `None` where none was given. */
  gameSpawn: LevelDecompileGameSpawn | null;
  /** Root the scene's objects were written under. */
  objectsRoot: string;
  /** Game textures root the textures were written under. */
  texturesRoot: string;
  /** Number of textures that a build and compile of the scene need, the terrain images among them. */
  textures: number;
  /** Parts and objects of an earlier decompile that this forced one removed. */
  removed: Array<string>;
  /** Counts of the static geometry, `None` where the level had no `level.geom`. */
  geometry: LevelDecompileGeometry | null;
};

/** Scene tool a decompile wrote, and the size of its part. */
export type LevelDecompileReportTool = {
  name: string;
  /** Number of objects in a text part, `None` for a binary part. */
  objects: number | null;
};

/** Request to decompile a level into a scene on disk, with defaults that follow the SDK's directory layout. */
export type LevelDecompileRequest = {
  /** Directory of the compiled level, `<gamedata>/levels/<level>`. */
  source: string;
  /** Main file of the scene, `<rawdata>/levels/<name>.level`, which names the level. */
  destination: string;
  /** Root the scene's objects are written under, by default `<rawdata>/objects`. */
  objects: string | null;
  /** Game textures root the scene's textures are written under, by default `<rawdata>/../gamedata/textures`. */
  textures: string | null;
  /**
   * Name of the game spawn in `gamedata/spawns` that replaces the entities of `level.spawn`, by default `all` where it
   * exists.
   */
  gameSpawn: string | null;
  surfaces: LevelSurfaces;
  /** Game material library, by default the `gamemtl.xr` of the level's gamedata where it exists. */
  gameMaterials: string | null;
  /** Compiler shader library, by default the `shaders_xrlc.xr` of the level's gamedata where it exists. */
  compilerShaders: string | null;
  /** Object library roots, such as an SDK's `rawdata/objects` ([`LevelDecompileOptions::libraries`]). */
  libraries: Array<string>;
  /**
   * Whether to overwrite existing files and remove an earlier decompile's stale parts and objects.
   *
   * Otherwise an existing scene or level object is refused before the level is read.
   */
  isForced: boolean;
};

/** Counts of the surfaces a decompile inferred. */
export type LevelDecompileSurfaces = {
  /** Number of triangles with the same three points as a collision face. */
  exactTriangles: number;
  /** Number of triangles above a collision face found by a short ray. */
  tracedTriangles: number;
  /** Number of triangles on no collision face. */
  uncollidedTriangles: number;
  /** Number of compiler shaders chosen, one per engine shader and kind of evidence. */
  compilerShaders: number;
  /** Number of collision materials the game material library does not define. */
  unknownGameMaterials: number;
};

/** Level file written by an export. */
export type LevelExportedFile = {
  name: string;
  size: number;
  previous: LevelExportedPrevious;
};

/**
 * State of a file before
 * [`LevelSceneExporter::write_to_directory`](crate::parts::LevelSceneExporter::write_to_directory) wrote it.
 */
export enum ELevelExportedPrevious {
  /** The directory had no such file. */
  NEW = "new",
  /** The directory had the same bytes. */
  SAME = "same",
  /** The directory had other bytes, now replaced. */
  CHANGED = "changed",
}

/** Every `ELevelExportedPrevious` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelExportedPrevious = `${ELevelExportedPrevious}`;

/** Counts of a geometry decompile, which account for every triangle the compiled level draws. */
export type LevelGeometryStats = {
  /** Full-detail triangles read from the sectors' static visuals. */
  staticTriangles: number;
  /** Faces of the sector shells. */
  faces: number;
  /** Shell faces that are two-sided, each folded from a triangle and its mirror. */
  twoSidedFaces: number;
  /** Triangles dropped as exact repeats of another of their surface. */
  repeatedTriangles: number;
  /** Full-detail triangles of the trees, summed over every placement. */
  treeTriangles: number;
  /** Tree models replaced by library trees. */
  libraryTreeModels?: number;
  /** Multi-use tree models written. */
  treeModels?: number;
  /** Placements of trees, library ones included. */
  treePlacements?: number;
  /** Placements of library objects found in the static geometry. */
  instances?: number;
  /** Distinct library objects those placements use. */
  instanceObjects?: number;
  /** Static triangles those placements took out of the shells, counted in [`Self::static_triangles`] too. */
  instanceTriangles?: number;
  /** Tree impostor visuals, which are not decompiled, since the Build makes them again. */
  impostors: number;
  /** Trees whose impostor strips were cut from the level's atlas. */
  treeImpostors?: number;
  /** Static triangles dropped as copies of wall marks, counted in [`Self::static_triangles`] too. */
  decalTriangles: number;
  /**
   * Static and collision-only triangles dropped as needles; the static ones are counted in [`Self::static_triangles`]
   * too.
   */
  needleTriangles?: number;
  /** Sectors that draw nothing, neither static geometry nor a placed object. */
  emptySectors: number;
  /** Faces of the collision form, zero without one. */
  collisionFaces: number;
  /** Collision faces only a tree's triangles lie on, such as trunks. */
  treeCollisionFaces: number;
  /** Collision faces only a placed library object's collision-only triangles lie on. */
  instanceCollisionFaces?: number;
  /** Faces of the collision object. */
  collisionOnlyFaces: number;
  /** Polygons of `level.hom`. */
  occluderPolygons: number;
  /** Polygons of `level.som`. */
  soundOccluderPolygons: number;
  /** Sound occlusion factors that no game material has; their polygons take the material `default`. */
  unmatchedSoundOcclusionFactors: number;
  /** Ladders folded back into objects of their own. */
  ladders?: number;
  /** Ladders among them whose packet kept no game material. */
  laddersOfDefaultMaterial?: number;
  /** Breakables folded back into objects of their own. */
  breakables?: number;
  /** Breakables whose part the level lacks, which stay entities. */
  breakablesWithoutPart?: number;
  /** Parts no breakable names, written as objects the scene does not place. */
  unplacedBreakables?: number;
};

/** Item a decompile or build left out, with the reason. */
export type LevelSceneFinding = {
  /** Compiled file holding it, such as `level.spawn`, or for an unused library file its path under the library's root. */
  file: string;
  /** Name of the item there, such as an entity's, or the library file's name. */
  object: string;
  reason: string;
};

/**
 * Choice the decompile made where the compiled files do not say; one about a part is recorded only when the part holds
 * something it applies to.
 */
export enum ELevelSceneInference {
  /** Objects are named `<prefix>_NNNN`, as the editor names new ones, after their file or tool. */
  OBJECT_NAMES = "objectNames",
  /**
   * Level options are a new level's under the level's name, except the light qualities, which come from the number of
   * sky and sun lights in `build.lights`.
   */
  LEVEL_OPTIONS = "levelOptions",
  /** Without a `level.ltx`, the level serves the game modes of its respawn points, or single player without any. */
  GAME_TYPES = "gameTypes",
  /** Build parameters are the editor's defaults, but with a weld distance of 0, since the geometry is already welded. */
  BUILD_PARAMETERS = "buildParameters",
  /** The camera stands at the origin without rotation. */
  CAMERA = "camera",
  /** Sound sources take a new source's distances, which the editor reads again from each sound file. */
  SOUND_SOURCE_DISTANCES = "soundSourceDistances",
  /** The wall mark tool and its decals take a new tool's brush size and turn. */
  WALLMARK_BRUSH = "wallmarkBrush",
  /** Glows have no rotation and no fixed-size flag, which the compiled level does not keep. */
  GLOW_TRANSFORMS_AND_FLAGS = "glowTransformsAndFlags",
  /**
   * A light's brightness is its diffuse channel of the largest magnitude, with its sign, and its colour the rest; the
   * compiled level keeps only their product.
   */
  LIGHT_BRIGHTNESS = "lightBrightness",
  /** A fuzzy light comes back as one light per point. */
  LIGHT_FUZZY_POINTS = "lightFuzzyPoints",
  /** A light that is only dynamic is put under `$static`, since the compiled level does not keep its control. */
  LIGHT_CONTROLS = "lightControls",
  /** An entity's volume comes back as an unturned, unscaled shape attached at its position under a generated name. */
  ENTITY_SHAPES = "entityShapes",
  /**
   * Static geometry comes back as one object per sector at the origin. Sectors take a new sector's colour, and sectors
   * and portals generated names.
   */
  SECTOR_SHELLS = "sectorShells",
  /**
   * Static surfaces are split by the game material of the collision under them, and take a `shaders_xrlc.xr` compiler
   * shader that fits, as the sidecar's `geometry.surfaces` records.
   */
  SURFACE_DRESS = "surfaceDress",
  /**
   * Collision faces no render triangle lies on come back as `<level>_collision`, a mesh per sector, dressed as GSC's
   * collision-only props (`prop\prop_fake_kollision`, `def_shaders\def_trans_v`, `def_shaders\def_kolizion_vertex`).
   */
  COLLISION_OBJECT = "collisionObject",
  /**
   * `level.hom` comes back as `<level>_hom` with the game material `materials\occ`, and `level.som` as the sound
   * occluder `<level>_som`. A sound polygon takes the lowest numbered game material with its sound occlusion factor.
   * Both are dressed with `prop\prop_fake_occ`.
   */
  OCCLUDERS = "occluders",
  /**
   * Each `climable_object` comes back as `<level>_ladder_<N>`, its box less the back face, instead of a spawn point.
   *
   * It is dressed as GSC's ladders (`prop\prop_fake_ladder`, `def_shaders\def_trans_v`,
   * `def_shaders\def_kolizion_vertex`), with `materials\fake_ladders` where the packet keeps no game material.
   */
  LADDERS = "ladders",
  /**
   * Each breakable part `meshes\brkbl#<N>.ogf` comes back as the static object `<level>_breakable_<N>` instead of a
   * spawn point, without its fragments, which a Build cuts anew at random.
   *
   * A part no breakable places comes back as `<level>_unplaced_breakable_<N>`, which the scene does not place.
   */
  BREAKABLE_PARTS = "breakableParts",
  /**
   * Library objects found in the static geometry are placed by reference at their best-fitting transform, with one
   * scale on every axis, and copied beside the scene's objects, as the sidecar's `geometry.instances` records.
   *
   * Of two objects drawing the same geometry, the larger is taken, then the one whose reference sorts first.
   */
  LIBRARY_INSTANCES = "libraryInstances",
  /**
   * Trees come back as multi-use objects `<level>_tree_<N>`, dressed as their first placement lies on the collision
   * form, with a scene object per placement.
   *
   * Impostor strips are cut from the level's atlas as `lod\lod_<model>` and its `_nm`. A model without one draws no
   * impostor after a rebuild.
   */
  TREE_MODELS = "treeModels",
  /**
   * Each detail model comes back as the first library object, by path, that draws its geometry, at the level's scale
   * range and flags. One that none draws comes back as `<level>_detail_<N>`, with the part of the atlas it draws from
   * as its texture.
   *
   * The tool takes a density of 0.3, a density factor of 1 and no base texture, colour indices or snap objects, and
   * the slots' light is zeroed, as the Build does before lighting.
   */
  DETAIL_OBJECTS = "detailObjects",
  /**
   * The AI map's generator settings, except the patch size, and its editor settings are a new tool's, since `level.ai`
   * keeps none.
   */
  AI_MAP_SETTINGS = "aiMapSettings",
  /**
   * The `bound_rect` of `level.ltx` comes back as the level-bound shape `level_bound_NNNN`, one metre tall around
   * height 0, since the file keeps only x and z.
   */
  MAP_BOUND = "mapBound",
  /**
   * Sections of `level.ltx` the Build does not write itself, such as a multiplayer map's anomaly sets, come back as
   * the build options' text, without blank and `;` lines.
   */
  BUILD_OPTIONS = "buildOptions",
}

/** Every `ELevelSceneInference` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelSceneInference = `${ELevelSceneInference}`;

/** Source of a decompiled level's game materials and compiler shaders. */
export enum ELevelSurfaces {
  /** Infers the game material from the collision face under each face, and a compiler shader that fits the level. */
  INFER = "infer",
  /** Uses `default` for both, as a new surface in the Actor Editor does. */
  DEFAULTS = "defaults",
}

/** Every `ELevelSurfaces` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelSurfaces = `${ELevelSurfaces}`;
