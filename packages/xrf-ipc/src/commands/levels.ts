// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { SessionRestore } from "#/types/xrf-editor-core";
import {
  CubeCaptureRequest,
  CubeExportRequest,
  LevelBuildResult,
  LevelDecompileResult,
  LevelOpenRequest,
  MapAnnotationsWriteRequest,
  MapCaptureRequest,
  MapExportOutcome,
  MapExportRequest,
  RecordingAvailability,
  RecordingOutcome,
  RecordingProgress,
  SceneBinaryToolsDescription,
  SceneDrawDescription,
  SceneHelpersDescription,
  SceneObjectId,
  SceneObjectsDescription,
  SceneOpenRequest,
  ScreenshotSaveRequest,
  SelectedSceneDescription,
  SequenceCaptureRequest,
  SequenceOutcome,
} from "#/types/xrf-editor-levels";
import { CaptureOutcome } from "#/types/xrf-editor-render";
import { WeatherCycleId } from "#/types/xrf-environment";
import { JobProgress } from "#/types/xrf-job";
import { LevelCompileRequest } from "#/types/xrf-level-compiler";
import { LevelObjectsDescription } from "#/types/xrf-level-presentation";
import { LevelBuildRequest, LevelDecompileRequest } from "#/types/xrf-level-rawdata";
import {
  LevelConsoleDefaults,
  LevelEntry,
  LevelMapDescription,
  LevelSpawnObjectDetails,
  LevelStart,
  LevelTextureReference,
  LevelWeatherCycle,
  LevelWeatherDescription,
  SelectedLevelDescription,
} from "#/types/xrf-level-source";
import { XraySurfaceDescriptor } from "#/types/xrf-material";
import { Sphere } from "#/types/xrf-math";
import { RenderViewportId } from "#/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";
import { WorldMusicCommand, WorldSoundReport } from "#/types/xrf-world";

/** The wire name of every command of the `levels` plugin. */
export enum ELevelsCommand {
  BUILD_LEVEL = "plugin:levels|build_level",
  CAPTURE_CUBE = "plugin:levels|capture_cube",
  CAPTURE_MAP = "plugin:levels|capture_map",
  CLOSE_LEVEL = "plugin:levels|close_level",
  CLOSE_SCENE = "plugin:levels|close_scene",
  COMMAND_MUSIC = "plugin:levels|command_music",
  COPY_SCREENSHOT = "plugin:levels|copy_screenshot",
  DECOMPILE_LEVEL = "plugin:levels|decompile_level",
  DELETE_RECORDING = "plugin:levels|delete_recording",
  DELETE_SCREENSHOT = "plugin:levels|delete_screenshot",
  DESCRIBE_CONSOLE_DEFAULTS = "plugin:levels|describe_console_defaults",
  DESCRIBE_LEVEL_MAP = "plugin:levels|describe_level_map",
  DESCRIBE_OBJECTS = "plugin:levels|describe_objects",
  DESCRIBE_RECORDING = "plugin:levels|describe_recording",
  DESCRIBE_SCENE_BINARY_TOOLS = "plugin:levels|describe_scene_binary_tools",
  DESCRIBE_SCENE_DRAW = "plugin:levels|describe_scene_draw",
  DESCRIBE_SCENE_HELPERS = "plugin:levels|describe_scene_helpers",
  DESCRIBE_SCENE_OBJECTS = "plugin:levels|describe_scene_objects",
  DESCRIBE_SOUND = "plugin:levels|describe_sound",
  DESCRIBE_SPAWN_OBJECT = "plugin:levels|describe_spawn_object",
  DESCRIBE_START = "plugin:levels|describe_start",
  DESCRIBE_SURFACES = "plugin:levels|describe_surfaces",
  DESCRIBE_TEXTURES = "plugin:levels|describe_textures",
  DESCRIBE_WEATHER = "plugin:levels|describe_weather",
  EXPORT_CUBE = "plugin:levels|export_cube",
  EXPORT_MAP = "plugin:levels|export_map",
  FIND_SCREENSHOT_PATH = "plugin:levels|find_screenshot_path",
  GET_VIEW_DIRECTORY = "plugin:levels|get_view_directory",
  LIST_LEVELS = "plugin:levels|list_levels",
  LOCATE_SCENE_OBJECT = "plugin:levels|locate_scene_object",
  OPEN_LEVEL = "plugin:levels|open_level",
  OPEN_SCENE = "plugin:levels|open_scene",
  READ_LEVEL_CYCLE = "plugin:levels|read_level_cycle",
  READ_VIEW = "plugin:levels|read_view",
  RESTORE_LEVEL = "plugin:levels|restore_level",
  RESTORE_SCENE = "plugin:levels|restore_scene",
  SAVE_SEQUENCE = "plugin:levels|save_sequence",
  SAVE_SCREENSHOT = "plugin:levels|save_screenshot",
  SAVE_VIEW = "plugin:levels|save_view",
  SHOW_LEVEL = "plugin:levels|show_level",
  SHOW_SCENE = "plugin:levels|show_scene",
  START_RECORDING = "plugin:levels|start_recording",
  STOP_RECORDING = "plugin:levels|stop_recording",
  WRITE_MAP_ANNOTATIONS = "plugin:levels|write_map_annotations",
  WRITE_SCREENSHOT_REPORT = "plugin:levels|write_screenshot_report",
}

/** Commands */
export const levelsCommands = {
  /**
   * Build a Level Editor scene into a level directory, as `level build` does, then compile it when `compile` is given,
   * as `level compile` does, in one job.
   *
   * A cancel stops the build between steps and the compile within its running step. The compile always works on the
   * directory the build wrote and is forced when the build is ([`LevelBuildRun::new`]).
   */
  buildLevel: (
    request: LevelBuildRequest,
    compile: LevelCompileRequest | null,
    jobId: string,
    progress: Channel<JobProgress>
  ) => __TAURI_INVOKE<LevelBuildResult>(ELevelsCommand.BUILD_LEVEL, { request, compile, jobId, progress }),
  /** Capture a cubemap around a viewport's camera face by face and write it to a PNG file as a horizontal cross. */
  captureCube: (request: CubeCaptureRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<CaptureOutcome>(ELevelsCommand.CAPTURE_CUBE, { request, jobId, progress }),
  /** Capture a level map in a viewport tile by tile and write it to a PNG file with its coverage in alpha. */
  captureMap: (request: MapCaptureRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<CaptureOutcome>(ELevelsCommand.CAPTURE_MAP, { request, jobId, progress }),
  /** Close the levels `session_ids` name, each once, unbinding it from its scope. */
  closeLevel: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(ELevelsCommand.CLOSE_LEVEL, { sessionIds }),
  /** Close the scenes `session_ids` name, each once, unbinding it from its scope. */
  closeScene: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(ELevelsCommand.CLOSE_SCENE, { sessionIds }),
  /**
   * Control the music of the level a viewport shows: the game's schedule, one chosen track, or a seek within the playing
   * track.
   *
   * Answers false for a viewport showing no level, a track the level lacks, or a seek across tracks.
   */
  commandMusic: (viewport: RenderViewportId, command: WorldMusicCommand) =>
    __TAURI_INVOKE<boolean>(ELevelsCommand.COMMAND_MUSIC, { viewport, command }),
  /**
   * Copy a screenshot of the screenshots directory to where the page names, as Save as does; read whole first, so a
   * failed copy leaves no partial file and keeps any file it would have replaced.
   */
  copyScreenshot: (path: string, target: string) =>
    __TAURI_INVOKE<null>(ELevelsCommand.COPY_SCREENSHOT, { path, target }),
  /**
   * Decompile a compiled level's directory into a Level Editor scene on disk, as `level decompile` does, reporting each
   * step and stopping between steps on request.
   */
  decompileLevel: (request: LevelDecompileRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<LevelDecompileResult>(ELevelsCommand.DECOMPILE_LEVEL, { request, jobId, progress }),
  /** Permanently delete a video from the recordings directory. */
  deleteRecording: (path: string) => __TAURI_INVOKE<null>(ELevelsCommand.DELETE_RECORDING, { path }),
  /**
   * Delete a screenshot of the screenshots directory for good, with what stands beside it: a screenshot's report, a
   * level map's annotations.
   */
  deleteScreenshot: (path: string) => __TAURI_INVOKE<null>(ELevelsCommand.DELETE_SCREENSHOT, { path }),
  /**
   * Describe what the open level's game runs its console with of how levels are lit and exposed: its `user.ltx` over
   * its shipped defaults; read again where a commit let the shipped ones go.
   */
  describeConsoleDefaults: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelConsoleDefaults>>(ELevelsCommand.DESCRIBE_CONSOLE_DEFAULTS, { sessionId }),
  /**
   * Describe where the open level's map lies over it, as its `level.ltx` places it, or none where it places none; read
   * again where a commit let it go.
   */
  describeLevelMap: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelMapDescription | null>>(ELevelsCommand.DESCRIBE_LEVEL_MAP, { sessionId }),
  /**
   * Describe the open level's objects and the visuals they are drawn as, reading no visual; an error where the spawn
   * cannot be read.
   */
  describeObjects: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelObjectsDescription>>(ELevelsCommand.DESCRIBE_OBJECTS, { sessionId }),
  /** Whether viewports can be recorded here, that is whether Media Foundation loads, and why not otherwise. */
  describeRecording: () => __TAURI_INVOKE<RecordingAvailability>(ELevelsCommand.DESCRIBE_RECORDING),
  /**
   * Describe the open scene's AI map, detail objects and wall marks by their counts alone.
   *
   * Call again after a commit that invalidates them.
   */
  describeSceneBinaryTools: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneBinaryToolsDescription>>(ELevelsCommand.DESCRIBE_SCENE_BINARY_TOOLS, {
      sessionId,
    }),
  /**
   * Describe the open scene's drawing: the extent of the drawn objects, to frame a camera on, and each object not drawn
   * because its library object is missing or unreadable.
   *
   * Call again after a commit that invalidates the library objects. Compile and texture failures are reported by the
   * viewport, not here.
   */
  describeSceneDraw: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneDrawDescription>>(ELevelsCommand.DESCRIBE_SCENE_DRAW, { sessionId }),
  /**
   * Describe the open scene's helpers: their extent, to frame a camera on a scene drawing only them, how many each
   * helped tool draws, and which spawn points draw as their models.
   *
   * Call again after a commit that invalidates them.
   */
  describeSceneHelpers: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneHelpersDescription>>(ELevelsCommand.DESCRIBE_SCENE_HELPERS, { sessionId }),
  /**
   * Describe the objects of the open scene's object tools, resolving each library object in the scene's objects roots.
   *
   * Call again after a commit that invalidates them.
   */
  describeSceneObjects: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneObjectsDescription>>(ELevelsCommand.DESCRIBE_SCENE_OBJECTS, { sessionId }),
  /**
   * Describe what the level a viewport shows plays: each sound with its position and heard loudness, the music, the
   * ambient channels, and every sound that could not play; none for a viewport showing no level.
   */
  describeSound: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<WorldSoundReport | null>(ELevelsCommand.DESCRIBE_SOUND, { viewport }),
  /** Describe one of the open level's spawned objects, by its index among them, as a level object's spawn id names it. */
  describeSpawnObject: (sessionId: SessionId, index: number) =>
    __TAURI_INVOKE<SessionSnapshot<LevelSpawnObjectDetails>>(ELevelsCommand.DESCRIBE_SPAWN_OBJECT, {
      sessionId,
      index,
    }),
  /** Describe where the open level opens, or none for a viewer to decide; decided again where a commit let it go. */
  describeStart: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelStart | null>>(ELevelsCommand.DESCRIBE_START, { sessionId }),
  /**
   * Describe how the renderer draws each entry of the open level's shader table, in its order, so the page names a
   * surface by the shader id a packed surface carries; resolved again where a commit let it go.
   */
  describeSurfaces: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<Array<XraySurfaceDescriptor>>>(ELevelsCommand.DESCRIBE_SURFACES, { sessionId }),
  /** Describe what every texture the open level's surfaces bind resolved to; resolved again where a commit let it go. */
  describeTextures: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<Array<LevelTextureReference>>>(ELevelsCommand.DESCRIBE_TEXTURES, { sessionId }),
  /**
   * Describe the open level's weather as its engine loads it: the cycles it plays, the effects, what they strike with,
   * the sun table and the level's own overrides.
   */
  describeWeather: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelWeatherDescription>>(ELevelsCommand.DESCRIBE_WEATHER, { sessionId }),
  /** Write a cubemap of the screenshots directory again as a cube DDS, six TGAs or six PNGs; answers the files written. */
  exportCube: (request: CubeExportRequest) => __TAURI_INVOKE<Array<string>>(ELevelsCommand.EXPORT_CUBE, { request }),
  /**
   * Write a level map of the screenshots directory again as a PNG, a TGA or a DDS, or its annotations alone as an SVG;
   * answers its size.
   */
  exportMap: (request: MapExportRequest) => __TAURI_INVOKE<MapExportOutcome>(ELevelsCommand.EXPORT_MAP, { request }),
  /**
   * The first free path for a screenshot named `name` in the screenshots directory, `-2`, `-3` and on added for one
   * taken within the same second.
   */
  findScreenshotPath: (name: string) => __TAURI_INVOKE<string>(ELevelsCommand.FIND_SCREENSHOT_PATH, { name }),
  /** The directory the level viewer's views are exported to and imported from by default, made where it is not yet. */
  getViewDirectory: () => __TAURI_INVOKE<string>(ELevelsCommand.GET_VIEW_DIRECTORY),
  /** Every compiled level the mounted roots hold, loose or archived alike, listed on the pool from a fresh search. */
  listLevels: (roots: XrayRoots) => __TAURI_INVOKE<Array<LevelEntry>>(ELevelsCommand.LIST_LEVELS, { roots }),
  /**
   * Locate one of the open scene's objects for a camera to frame, as a sphere in renderer space about its placed box or
   * its helper; none for an object that draws nothing.
   */
  locateSceneObject: (sessionId: SessionId, object: SceneObjectId) =>
    __TAURI_INVOKE<SessionSnapshot<Sphere | null>>(ELevelsCommand.LOCATE_SCENE_OBJECT, { sessionId, object }),
  /** Select a compiled level and report what it is built out of, without reading any of its geometry. */
  openLevel: (sessionId: SessionId, request: LevelOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<SelectedLevelDescription>>(ELevelsCommand.OPEN_LEVEL, { sessionId, request }),
  /**
   * Open a Level Editor scene from its `.level`, listing its tools' part files and what the editor would skip or refuse,
   * without reading their objects.
   */
  openScene: (sessionId: SessionId, request: SceneOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<SelectedSceneDescription>>(ELevelsCommand.OPEN_SCENE, { sessionId, request }),
  /**
   * Read any cycle or effect of the game as the open level's engine loads it, for a viewer playing one the level does
   * not offer itself.
   */
  readLevelCycle: (sessionId: SessionId, cycle: WeatherCycleId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelWeatherCycle>>(ELevelsCommand.READ_LEVEL_CYCLE, { sessionId, cycle }),
  /** Read a level view's JSON file as text, for the page to check and import. */
  readView: (path: string) => __TAURI_INVOKE<string>(ELevelsCommand.READ_VIEW, { path }),
  /**
   * Restore the level `tool` holds in the asking window, the newest it opened, without reading the level again: as a
   * page attaches to it, or reads it again after a commit derived it anew. Its parts are read by their own queries.
   */
  restoreLevel: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SelectedLevelDescription>>(ELevelsCommand.RESTORE_LEVEL, { tool }),
  /**
   * Restore the newest scene `tool` opened in the asking window without reading it again, for a page attaching to it or
   * refreshing after a commit. Its parts have their own queries.
   */
  restoreScene: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SelectedSceneDescription>>(ELevelsCommand.RESTORE_SCENE, { tool }),
  /**
   * Draw a sequence of consecutive frames in a viewport and write each with its G-buffer flags into a new sequences
   * directory, plus the camera's sound and a video when asked; answers once the last is written.
   *
   * A sequence with sound is refused up front when the viewport's level plays none; a sequence that fails once its
   * directory is made removes the directory.
   */
  saveSequence: (request: SequenceCaptureRequest) =>
    __TAURI_INVOKE<SequenceOutcome>(ELevelsCommand.SAVE_SEQUENCE, { request }),
  /**
   * Write a viewport's next finished frame to a PNG file of the level viewer's screenshots directory: the whole viewport
   * at its drawn size, without its overlays or its selection's outline, its level objects' helpers over it where asked.
   */
  saveScreenshot: (request: ScreenshotSaveRequest) => __TAURI_INVOKE<null>(ELevelsCommand.SAVE_SCREENSHOT, { request }),
  /** Write a level view as its JSON text to the JSON file the page names. */
  saveView: (path: string, text: string) => __TAURI_INVOKE<null>(ELevelsCommand.SAVE_VIEW, { path, text }),
  /**
   * Draw the open level in a viewport, its sectors and textures read by the renderer, with its tree's shader overrides;
   * no session draws none. Answers
   * the scene drawn, which the viewport's load reports name, or none. The source may resolve the level's surfaces, so
   * it is made on the pool, after the ticket that keeps a level asked for later from being replaced by this one.
   */
  showLevel: (viewport: RenderViewportId, sessionId: SessionId | null) =>
    __TAURI_INVOKE<number | null>(ELevelsCommand.SHOW_LEVEL, { viewport, sessionId }),
  /**
   * Draw the open scene in a viewport, or nothing without a session; answers the drawn scene's id, which the viewport's
   * load reports carry, or none.
   *
   * Each object's model is compiled from its `.object` on demand, with textures and shader overrides from the scene's
   * game data. A later show
   * on the same viewport wins over this one.
   */
  showScene: (viewport: RenderViewportId, sessionId: SessionId | null) =>
    __TAURI_INVOKE<number | null>(ELevelsCommand.SHOW_SCENE, { viewport, sessionId }),
  /**
   * Record a viewport and what its camera hears into a new video in the recordings directory, at its current drawn size;
   * answers the file.
   *
   * Until it stops, the recorded camera is heard whichever window has focus. `progress` gets a few updates a second,
   * and the reason when the recording ends by itself. The recording stops and finishes when the asking window's page
   * reloads or the window closes.
   */
  startRecording: (viewport: RenderViewportId, name: string, progress: Channel<RecordingProgress>) =>
    __TAURI_INVOKE<string>(ELevelsCommand.START_RECORDING, { viewport, name, progress }),
  /**
   * Stop the recording, running or self-ended, and finish its video; answers what was written. The heard camera follows
   * focus again.
   */
  stopRecording: () => __TAURI_INVOKE<RecordingOutcome>(ELevelsCommand.STOP_RECORDING),
  /** Draw the open level's annotations over one of its level maps and write them beside it as an SVG; answers the SVG. */
  writeMapAnnotations: (sessionId: SessionId, request: MapAnnotationsWriteRequest) =>
    __TAURI_INVOKE<SessionSnapshot<string>>(ELevelsCommand.WRITE_MAP_ANNOTATIONS, { sessionId, request }),
  /** Write a screenshot's report beside it in the screenshots directory, as its JSON text; answers where it was written. */
  writeScreenshotReport: (path: string, text: string) =>
    __TAURI_INVOKE<string>(ELevelsCommand.WRITE_SCREENSHOT_REPORT, { path, text }),
};

/** What each command of the `levels` plugin takes and resolves to, keyed by its wire name. */
export interface ILevelsCommandSignatures {
  [ELevelsCommand.BUILD_LEVEL]: IIpcCommandSignature<
    typeof levelsCommands.buildLevel,
    ["request", "compile", "jobId", "progress"]
  >;
  [ELevelsCommand.CAPTURE_CUBE]: IIpcCommandSignature<
    typeof levelsCommands.captureCube,
    ["request", "jobId", "progress"]
  >;
  [ELevelsCommand.CAPTURE_MAP]: IIpcCommandSignature<
    typeof levelsCommands.captureMap,
    ["request", "jobId", "progress"]
  >;
  [ELevelsCommand.CLOSE_LEVEL]: IIpcCommandSignature<typeof levelsCommands.closeLevel, ["sessionIds"]>;
  [ELevelsCommand.CLOSE_SCENE]: IIpcCommandSignature<typeof levelsCommands.closeScene, ["sessionIds"]>;
  [ELevelsCommand.COMMAND_MUSIC]: IIpcCommandSignature<typeof levelsCommands.commandMusic, ["viewport", "command"]>;
  [ELevelsCommand.COPY_SCREENSHOT]: IIpcCommandSignature<typeof levelsCommands.copyScreenshot, ["path", "target"]>;
  [ELevelsCommand.DECOMPILE_LEVEL]: IIpcCommandSignature<
    typeof levelsCommands.decompileLevel,
    ["request", "jobId", "progress"]
  >;
  [ELevelsCommand.DELETE_RECORDING]: IIpcCommandSignature<typeof levelsCommands.deleteRecording, ["path"]>;
  [ELevelsCommand.DELETE_SCREENSHOT]: IIpcCommandSignature<typeof levelsCommands.deleteScreenshot, ["path"]>;
  [ELevelsCommand.DESCRIBE_CONSOLE_DEFAULTS]: IIpcCommandSignature<
    typeof levelsCommands.describeConsoleDefaults,
    ["sessionId"]
  >;
  [ELevelsCommand.DESCRIBE_LEVEL_MAP]: IIpcCommandSignature<typeof levelsCommands.describeLevelMap, ["sessionId"]>;
  [ELevelsCommand.DESCRIBE_OBJECTS]: IIpcCommandSignature<typeof levelsCommands.describeObjects, ["sessionId"]>;
  [ELevelsCommand.DESCRIBE_RECORDING]: IIpcCommandSignature<typeof levelsCommands.describeRecording, []>;
  [ELevelsCommand.DESCRIBE_SCENE_BINARY_TOOLS]: IIpcCommandSignature<
    typeof levelsCommands.describeSceneBinaryTools,
    ["sessionId"]
  >;
  [ELevelsCommand.DESCRIBE_SCENE_DRAW]: IIpcCommandSignature<typeof levelsCommands.describeSceneDraw, ["sessionId"]>;
  [ELevelsCommand.DESCRIBE_SCENE_HELPERS]: IIpcCommandSignature<
    typeof levelsCommands.describeSceneHelpers,
    ["sessionId"]
  >;
  [ELevelsCommand.DESCRIBE_SCENE_OBJECTS]: IIpcCommandSignature<
    typeof levelsCommands.describeSceneObjects,
    ["sessionId"]
  >;
  [ELevelsCommand.DESCRIBE_SOUND]: IIpcCommandSignature<typeof levelsCommands.describeSound, ["viewport"]>;
  [ELevelsCommand.DESCRIBE_SPAWN_OBJECT]: IIpcCommandSignature<
    typeof levelsCommands.describeSpawnObject,
    ["sessionId", "index"]
  >;
  [ELevelsCommand.DESCRIBE_START]: IIpcCommandSignature<typeof levelsCommands.describeStart, ["sessionId"]>;
  [ELevelsCommand.DESCRIBE_SURFACES]: IIpcCommandSignature<typeof levelsCommands.describeSurfaces, ["sessionId"]>;
  [ELevelsCommand.DESCRIBE_TEXTURES]: IIpcCommandSignature<typeof levelsCommands.describeTextures, ["sessionId"]>;
  [ELevelsCommand.DESCRIBE_WEATHER]: IIpcCommandSignature<typeof levelsCommands.describeWeather, ["sessionId"]>;
  [ELevelsCommand.EXPORT_CUBE]: IIpcCommandSignature<typeof levelsCommands.exportCube, ["request"]>;
  [ELevelsCommand.EXPORT_MAP]: IIpcCommandSignature<typeof levelsCommands.exportMap, ["request"]>;
  [ELevelsCommand.FIND_SCREENSHOT_PATH]: IIpcCommandSignature<typeof levelsCommands.findScreenshotPath, ["name"]>;
  [ELevelsCommand.GET_VIEW_DIRECTORY]: IIpcCommandSignature<typeof levelsCommands.getViewDirectory, []>;
  [ELevelsCommand.LIST_LEVELS]: IIpcCommandSignature<typeof levelsCommands.listLevels, ["roots"]>;
  [ELevelsCommand.LOCATE_SCENE_OBJECT]: IIpcCommandSignature<
    typeof levelsCommands.locateSceneObject,
    ["sessionId", "object"]
  >;
  [ELevelsCommand.OPEN_LEVEL]: IIpcCommandSignature<typeof levelsCommands.openLevel, ["sessionId", "request"]>;
  [ELevelsCommand.OPEN_SCENE]: IIpcCommandSignature<typeof levelsCommands.openScene, ["sessionId", "request"]>;
  [ELevelsCommand.READ_LEVEL_CYCLE]: IIpcCommandSignature<typeof levelsCommands.readLevelCycle, ["sessionId", "cycle"]>;
  [ELevelsCommand.READ_VIEW]: IIpcCommandSignature<typeof levelsCommands.readView, ["path"]>;
  [ELevelsCommand.RESTORE_LEVEL]: IIpcCommandSignature<typeof levelsCommands.restoreLevel, ["tool"]>;
  [ELevelsCommand.RESTORE_SCENE]: IIpcCommandSignature<typeof levelsCommands.restoreScene, ["tool"]>;
  [ELevelsCommand.SAVE_SEQUENCE]: IIpcCommandSignature<typeof levelsCommands.saveSequence, ["request"]>;
  [ELevelsCommand.SAVE_SCREENSHOT]: IIpcCommandSignature<typeof levelsCommands.saveScreenshot, ["request"]>;
  [ELevelsCommand.SAVE_VIEW]: IIpcCommandSignature<typeof levelsCommands.saveView, ["path", "text"]>;
  [ELevelsCommand.SHOW_LEVEL]: IIpcCommandSignature<typeof levelsCommands.showLevel, ["viewport", "sessionId"]>;
  [ELevelsCommand.SHOW_SCENE]: IIpcCommandSignature<typeof levelsCommands.showScene, ["viewport", "sessionId"]>;
  [ELevelsCommand.START_RECORDING]: IIpcCommandSignature<
    typeof levelsCommands.startRecording,
    ["viewport", "name", "progress"]
  >;
  [ELevelsCommand.STOP_RECORDING]: IIpcCommandSignature<typeof levelsCommands.stopRecording, []>;
  [ELevelsCommand.WRITE_MAP_ANNOTATIONS]: IIpcCommandSignature<
    typeof levelsCommands.writeMapAnnotations,
    ["sessionId", "request"]
  >;
  [ELevelsCommand.WRITE_SCREENSHOT_REPORT]: IIpcCommandSignature<
    typeof levelsCommands.writeScreenshotReport,
    ["path", "text"]
  >;
}
