// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { LevelCompileRequest } from "#/types/xray-level-compiler";
import { LevelBuildRequest, LevelDecompileRequest } from "#/types/xray-level-rawdata";
import { SessionRestore } from "#/types/xrf-editor-core";
import {
  LevelBuildResult,
  LevelDecompileResult,
  LevelOpenRequest,
  MapAnnotationsWriteOutcome,
  MapAnnotationsWriteRequest,
  MapCaptureRequest,
  MapExportOutcome,
  MapExportRequest,
  MapPlanOutcome,
  RecordingAvailability,
  RecordingOutcome,
  RecordingProgress,
  SceneBinaryToolsDescription,
  SceneDrawDescription,
  SceneHelpersDescription,
  SceneObjectDescription,
  SceneObjectId,
  SceneObjectsOutline,
  SceneOpenRequest,
  ScreenshotSaveRequest,
  SelectedSceneDescription,
  SequenceCaptureRequest,
  SequenceOutcome,
} from "#/types/xrf-editor-levels";
import { CaptureOutcome } from "#/types/xrf-editor-render";
import { WeatherCycleId } from "#/types/xrf-environment";
import { JobProgress } from "#/types/xrf-job";
import { LevelMapRequest } from "#/types/xrf-level-map-renderer";
import { LevelObjectsDescription } from "#/types/xrf-level-presentation";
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
import { XraySurfaceDescriptor } from "#/types/xrf-material-xray-import";
import { Sphere } from "#/types/xrf-math";
import { RenderViewportId } from "#/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";
import { WorldMusicCommand, WorldSoundReport } from "#/types/xrf-world";

/** The wire name of every command of the `levels` plugin. */
export enum ELevelsCommand {
  BUILD_LEVEL = "plugin:levels|build_level",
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
  DESCRIBE_SCENE_OBJECT = "plugin:levels|describe_scene_object",
  DESCRIBE_SCENE_OBJECTS = "plugin:levels|describe_scene_objects",
  DESCRIBE_SOUND = "plugin:levels|describe_sound",
  DESCRIBE_SPAWN_OBJECT = "plugin:levels|describe_spawn_object",
  DESCRIBE_START = "plugin:levels|describe_start",
  DESCRIBE_SURFACES = "plugin:levels|describe_surfaces",
  DESCRIBE_TEXTURES = "plugin:levels|describe_textures",
  DESCRIBE_WEATHER = "plugin:levels|describe_weather",
  EXPORT_MAP = "plugin:levels|export_map",
  FIND_SCREENSHOT_PATH = "plugin:levels|find_screenshot_path",
  GET_VIEW_DIRECTORY = "plugin:levels|get_view_directory",
  LIST_LEVELS = "plugin:levels|list_levels",
  LOCATE_SCENE_OBJECT = "plugin:levels|locate_scene_object",
  OPEN_LEVEL = "plugin:levels|open_level",
  OPEN_SCENE = "plugin:levels|open_scene",
  PLAN_MAP = "plugin:levels|plan_map",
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
   * Builds a Level Editor scene into a level directory, as `xray-level build` does, then compiles it when `compile` is
   * given, as `xray-level compile` does, in one job.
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
  /** Captures a level map in a viewport tile by tile and writes it to a PNG file, with its coverage in alpha. */
  captureMap: (request: MapCaptureRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<CaptureOutcome>(ELevelsCommand.CAPTURE_MAP, { request, jobId, progress }),
  /** Closes each level named in `session_ids` once, unbinding it from its scope. */
  closeLevel: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(ELevelsCommand.CLOSE_LEVEL, { sessionIds }),
  /** Closes each scene named in `session_ids` once, unbinding it from its scope. */
  closeScene: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(ELevelsCommand.CLOSE_SCENE, { sessionIds }),
  /**
   * Controls the music of the level a viewport shows: the game's schedule, one chosen track, or a seek within the
   * playing track.
   *
   * Returns false for a viewport showing no level, a track the level lacks, or a seek across tracks.
   */
  commandMusic: (viewport: RenderViewportId, command: WorldMusicCommand) =>
    __TAURI_INVOKE<boolean>(ELevelsCommand.COMMAND_MUSIC, { viewport, command }),
  /**
   * Copies a screenshot to a path the user chose. A failed copy leaves no partial file and keeps the file it would have
   * replaced.
   */
  copyScreenshot: (path: string, target: string) =>
    __TAURI_INVOKE<null>(ELevelsCommand.COPY_SCREENSHOT, { path, target }),
  /**
   * Decompiles a compiled level's directory into a Level Editor scene on disk, as `xray-level decompile` does, reporting
   * each step. A cancel stops it between steps.
   */
  decompileLevel: (request: LevelDecompileRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<LevelDecompileResult>(ELevelsCommand.DECOMPILE_LEVEL, { request, jobId, progress }),
  /** Permanently deletes a video from the recordings directory. */
  deleteRecording: (path: string) => __TAURI_INVOKE<null>(ELevelsCommand.DELETE_RECORDING, { path }),
  /** Permanently deletes a screenshot and the files beside it: a screenshot's report and a level map's annotations. */
  deleteScreenshot: (path: string) => __TAURI_INVOKE<null>(ELevelsCommand.DELETE_SCREENSHOT, { path }),
  /**
   * Describes the console settings that light and expose the open level: its game's `user.ltx` over the shipped
   * defaults.
   *
   * Call again after a commit that invalidates them.
   */
  describeConsoleDefaults: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelConsoleDefaults>>(ELevelsCommand.DESCRIBE_CONSOLE_DEFAULTS, { sessionId }),
  /**
   * Describes the area the open level's map covers, from its `level.ltx`, or none when it sets no map.
   *
   * Call again after a commit that invalidates it.
   */
  describeLevelMap: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelMapDescription | null>>(ELevelsCommand.DESCRIBE_LEVEL_MAP, { sessionId }),
  /**
   * Describes the open level's objects and the names of their visuals, without reading a visual. Fails when the spawn
   * cannot be read.
   */
  describeObjects: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelObjectsDescription>>(ELevelsCommand.DESCRIBE_OBJECTS, { sessionId }),
  /** Describes whether viewports can be recorded here, which needs Media Foundation, and the reason when they cannot. */
  describeRecording: () => __TAURI_INVOKE<RecordingAvailability>(ELevelsCommand.DESCRIBE_RECORDING),
  /**
   * Describes the open scene's AI map, detail objects and wall marks by their counts.
   *
   * Call again after a commit that invalidates them.
   */
  describeSceneBinaryTools: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneBinaryToolsDescription>>(ELevelsCommand.DESCRIBE_SCENE_BINARY_TOOLS, {
      sessionId,
    }),
  /**
   * Describes the open scene's drawing: the extent of the drawn objects, and each object not drawn because its library
   * object is missing or unreadable.
   *
   * Call again after a commit that invalidates the library objects. The viewport reports compile and texture failures.
   */
  describeSceneDraw: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneDrawDescription>>(ELevelsCommand.DESCRIBE_SCENE_DRAW, { sessionId }),
  /**
   * Describes the open scene's helpers: their extent, the number each tool draws, and the spawn points drawn as models.
   *
   * Call again after a commit that invalidates them.
   */
  describeSceneHelpers: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneHelpersDescription>>(ELevelsCommand.DESCRIBE_SCENE_HELPERS, { sessionId }),
  /**
   * Describes one object of the open scene with all its properties, or none when the scene has no object `id`.
   *
   * Call again after a commit that invalidates the scene's objects.
   */
  describeSceneObject: (sessionId: SessionId, id: SceneObjectId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneObjectDescription | null>>(ELevelsCommand.DESCRIBE_SCENE_OBJECT, {
      sessionId,
      id,
    }),
  /**
   * Lists the objects of the open scene's object tools for the outliner; `describe_scene_object` describes one with all
   * its properties.
   *
   * Call again after a commit that invalidates them.
   */
  describeSceneObjects: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<SceneObjectsOutline>>(ELevelsCommand.DESCRIBE_SCENE_OBJECTS, { sessionId }),
  /**
   * Describes the sound of the level a viewport shows, or none when it shows no level.
   *
   * It lists each sound with its position and heard loudness, the music, the ambient channels, and every sound that
   * could not play.
   */
  describeSound: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<WorldSoundReport | null>(ELevelsCommand.DESCRIBE_SOUND, { viewport }),
  /** Describes one spawned object of the open level, by the spawn id of a level object. */
  describeSpawnObject: (sessionId: SessionId, index: number) =>
    __TAURI_INVOKE<SessionSnapshot<LevelSpawnObjectDetails>>(ELevelsCommand.DESCRIBE_SPAWN_OBJECT, {
      sessionId,
      index,
    }),
  /**
   * Describes the open level's start position, or none when the viewer must choose one.
   *
   * Call again after a commit that invalidates it.
   */
  describeStart: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelStart | null>>(ELevelsCommand.DESCRIBE_START, { sessionId }),
  /**
   * Describes how the renderer draws each entry of the open level's shader table, in order, so the shader id of a packed
   * surface indexes the list.
   *
   * Call again after a commit that invalidates them.
   */
  describeSurfaces: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<Array<XraySurfaceDescriptor>>>(ELevelsCommand.DESCRIBE_SURFACES, { sessionId }),
  /**
   * Describes the files resolved for every texture the open level's surfaces bind.
   *
   * Call again after a commit that invalidates them.
   */
  describeTextures: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<Array<LevelTextureReference>>>(ELevelsCommand.DESCRIBE_TEXTURES, { sessionId }),
  /**
   * Describes the open level's weather as its engine loads it: its cycles, effects, thunderbolts, sun table and the
   * level's own overrides.
   */
  describeWeather: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelWeatherDescription>>(ELevelsCommand.DESCRIBE_WEATHER, { sessionId }),
  /** Exports a level map capture as a PNG, a TGA or a DDS, or its annotations alone as an SVG, and returns its size. */
  exportMap: (request: MapExportRequest) => __TAURI_INVOKE<MapExportOutcome>(ELevelsCommand.EXPORT_MAP, { request }),
  /** Returns the first free path for a screenshot named `name`, adding `-2`, `-3` and so on when the name is taken. */
  findScreenshotPath: (name: string) => __TAURI_INVOKE<string>(ELevelsCommand.FIND_SCREENSHOT_PATH, { name }),
  /** Returns the default directory for exporting and importing views, creating it when missing. */
  getViewDirectory: () => __TAURI_INVOKE<string>(ELevelsCommand.GET_VIEW_DIRECTORY),
  /** Lists every compiled level in the mounted roots, loose or archived, from a new search. */
  listLevels: (roots: XrayRoots) => __TAURI_INVOKE<Array<LevelEntry>>(ELevelsCommand.LIST_LEVELS, { roots }),
  /**
   * Returns a sphere in renderer space around an object of the open scene, for a camera to frame, or none for an object
   * that draws nothing.
   */
  locateSceneObject: (sessionId: SessionId, object: SceneObjectId) =>
    __TAURI_INVOKE<SessionSnapshot<Sphere | null>>(ELevelsCommand.LOCATE_SCENE_OBJECT, { sessionId, object }),
  /** Opens a compiled level and describes its contents, without reading its geometry. */
  openLevel: (sessionId: SessionId, request: LevelOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<SelectedLevelDescription>>(ELevelsCommand.OPEN_LEVEL, { sessionId, request }),
  /**
   * Opens a Level Editor scene from its `.level` and lists its tools' part files and what the editor would skip or
   * refuse, without reading the objects.
   */
  openScene: (sessionId: SessionId, request: SceneOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<SelectedSceneDescription>>(ELevelsCommand.OPEN_SCENE, { sessionId, request }),
  /** Returns the size and quality a level map would be captured at, and the supersampling its size allows. */
  planMap: (map: LevelMapRequest) => __TAURI_INVOKE<MapPlanOutcome>(ELevelsCommand.PLAN_MAP, { map }),
  /**
   * Reads any weather cycle or effect of the game as the open level's engine loads it, including one the level does not
   * list.
   */
  readLevelCycle: (sessionId: SessionId, cycle: WeatherCycleId) =>
    __TAURI_INVOKE<SessionSnapshot<LevelWeatherCycle>>(ELevelsCommand.READ_LEVEL_CYCLE, { sessionId, cycle }),
  /** Reads a level view's JSON file as text; the page validates it. */
  readView: (path: string) => __TAURI_INVOKE<string>(ELevelsCommand.READ_VIEW, { path }),
  /**
   * Restores the newest level `tool` opened in the calling window without reading it again, for a page attaching to it
   * or refreshing after a commit. Its parts have their own queries.
   */
  restoreLevel: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SelectedLevelDescription>>(ELevelsCommand.RESTORE_LEVEL, { tool }),
  /**
   * Restores the newest scene `tool` opened in the calling window without reading it again, for a page attaching to it
   * or refreshing after a commit. Its parts have their own queries.
   */
  restoreScene: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SelectedSceneDescription>>(ELevelsCommand.RESTORE_SCENE, { tool }),
  /**
   * Draws a sequence of consecutive frames in a viewport and writes each, with its G-buffer flags, into a new sequences
   * directory. Returns once the last is written.
   *
   * The camera's sound and a video are written on request. Sound is refused up front when the viewport's level plays
   * none. A sequence that fails removes its directory.
   */
  saveSequence: (request: SequenceCaptureRequest) =>
    __TAURI_INVOKE<SequenceOutcome>(ELevelsCommand.SAVE_SEQUENCE, { request }),
  /**
   * Writes a viewport's next finished frame, at its drawn size, to a PNG of the screenshots directory.
   *
   * Overlays and the selection outline are left out; the level objects' helpers are drawn on request.
   */
  saveScreenshot: (request: ScreenshotSaveRequest) => __TAURI_INVOKE<null>(ELevelsCommand.SAVE_SCREENSHOT, { request }),
  /** Writes a level view's JSON text to the file `path`. */
  saveView: (path: string, text: string) => __TAURI_INVOKE<null>(ELevelsCommand.SAVE_VIEW, { path, text }),
  /**
   * Draws the open level in a viewport, or nothing without a session, and returns the drawn scene's id, which the
   * viewport's load reports carry, or none.
   *
   * Its tree's shader overrides apply. The source may resolve the level's surfaces, so it is built on the pool. A later
   * show on the same viewport wins over this one.
   */
  showLevel: (viewport: RenderViewportId, sessionId: SessionId | null) =>
    __TAURI_INVOKE<number | null>(ELevelsCommand.SHOW_LEVEL, { viewport, sessionId }),
  /**
   * Draws the open scene in a viewport, or nothing without a session, and returns the drawn scene's id, which the
   * viewport's load reports carry, or none.
   *
   * Each object's model is compiled from its `.object` on demand, with textures and shader overrides from the scene's
   * game data. A later show on the same viewport wins over this one.
   */
  showScene: (viewport: RenderViewportId, sessionId: SessionId | null) =>
    __TAURI_INVOKE<number | null>(ELevelsCommand.SHOW_SCENE, { viewport, sessionId }),
  /**
   * Records a viewport and its camera's sound into a new video of the recordings directory, at the viewport's drawn
   * size, and returns the file.
   *
   * Until the recording stops, the recorded camera is heard regardless of window focus. `progress` receives a few
   * updates a second, and the reason when the recording ends by itself. The recording also stops when the calling
   * window's page reloads or the window closes.
   */
  startRecording: (viewport: RenderViewportId, name: string, progress: Channel<RecordingProgress>) =>
    __TAURI_INVOKE<string>(ELevelsCommand.START_RECORDING, { viewport, name, progress }),
  /**
   * Stops the recording, finishes its video and returns a summary; one that already ended by itself is finished too. The
   * heard camera follows focus again.
   */
  stopRecording: () => __TAURI_INVOKE<RecordingOutcome>(ELevelsCommand.STOP_RECORDING),
  /**
   * Draws the open level's annotations over one of its level maps, writes them beside it as an SVG, and returns the SVG
   * with the files of the level it lacks.
   */
  writeMapAnnotations: (sessionId: SessionId, request: MapAnnotationsWriteRequest) =>
    __TAURI_INVOKE<SessionSnapshot<MapAnnotationsWriteOutcome>>(ELevelsCommand.WRITE_MAP_ANNOTATIONS, {
      sessionId,
      request,
    }),
  /** Writes a screenshot's report beside it as JSON and returns the report's path. */
  writeScreenshotReport: (path: string, text: string) =>
    __TAURI_INVOKE<string>(ELevelsCommand.WRITE_SCREENSHOT_REPORT, { path, text }),
};

/** What each command of the `levels` plugin takes and resolves to, keyed by its wire name. */
export interface ILevelsCommandSignatures {
  [ELevelsCommand.BUILD_LEVEL]: IIpcCommandSignature<
    typeof levelsCommands.buildLevel,
    ["request", "compile", "jobId", "progress"]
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
  [ELevelsCommand.DESCRIBE_SCENE_OBJECT]: IIpcCommandSignature<
    typeof levelsCommands.describeSceneObject,
    ["sessionId", "id"]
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
  [ELevelsCommand.PLAN_MAP]: IIpcCommandSignature<typeof levelsCommands.planMap, ["map"]>;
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
