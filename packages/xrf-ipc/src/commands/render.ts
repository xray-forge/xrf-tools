// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { RenderPickRequest, ViewportEvent } from "#/types/xrf-editor-render";
import {
  RenderBackendAvailability,
  RenderDeviceReport,
  RenderFrameReport,
  RenderLevelHit,
  RenderLibraries,
  RenderLoadReport,
  RenderMemoryReport,
  RenderOverlay,
  RenderRetainId,
  RenderSelection,
  RenderSettings,
  RenderTextureReport,
  RenderViewOptions,
  RenderViewportId,
  RenderViewportLayout,
} from "#/types/xrf-renderer-contract";
import {
  EWorldWeatherTransition,
  WorldCamera,
  WorldCameraCommand,
  WorldInputEvent,
  WorldLevelFindings,
  WorldModelPose,
  WorldSurfaceGeometry,
  WorldToggles,
  WorldWeatherControl,
  WorldWeatherPlay,
} from "#/types/xrf-world";

/** The wire name of every command of the `render` plugin. */
export enum ERenderCommand {
  ATTACH_VIEWPORT = "plugin:render|attach_viewport",
  COMMAND_CAMERA = "plugin:render|command_camera",
  CONFIGURE = "plugin:render|configure",
  DESCRIBE_FRAME = "plugin:render|describe_frame",
  DESCRIBE_LIBRARIES = "plugin:render|describe_libraries",
  DESCRIBE_LOAD = "plugin:render|describe_load",
  DESCRIBE_MEMORY = "plugin:render|describe_memory",
  DESCRIBE_FINDINGS = "plugin:render|describe_findings",
  DESCRIBE_TEXTURE_LOADS = "plugin:render|describe_texture_loads",
  DETACH_VIEWPORT = "plugin:render|detach_viewport",
  RETAIN = "plugin:render|retain",
  LIST_BACKENDS = "plugin:render|list_backends",
  LISTEN_VIEWPORT = "plugin:render|listen_viewport",
  LOCATE_SPAWN_OBJECT = "plugin:render|locate_spawn_object",
  MARK_PROFILE = "plugin:render|mark_profile",
  MEASURE_SURFACES = "plugin:render|measure_surfaces",
  PICK = "plugin:render|pick",
  POSE_MODEL = "plugin:render|pose_model",
  PLAY_AMBIENT_EFFECT = "plugin:render|play_ambient_effect",
  PLAY_WEATHER = "plugin:render|play_weather",
  PLAY_WEATHER_EFFECT = "plugin:render|play_weather_effect",
  RELEASE_RETAIN = "plugin:render|release_retain",
  SAVE_CAPTURE = "plugin:render|save_capture",
  SEEK_WEATHER = "plugin:render|seek_weather",
  SEND_INPUT = "plugin:render|send_input",
  SET_CAMERA = "plugin:render|set_camera",
  SET_OVERLAYS = "plugin:render|set_overlays",
  SET_SELECTION = "plugin:render|set_selection",
  SET_VIEW_OPTIONS = "plugin:render|set_view_options",
  SET_VIEWPORT_LAYOUT = "plugin:render|set_viewport_layout",
  SET_WEATHER_CONTROL = "plugin:render|set_weather_control",
  SET_WORLD_TOGGLES = "plugin:render|set_world_toggles",
  STEP_CLOCK = "plugin:render|step_clock",
  WATCH_DEVICE = "plugin:render|watch_device",
}

/** Commands */
export const renderCommands = {
  /**
   * Starts drawing a native viewport into the calling window.
   *
   * Its frame costs and camera position are reported through `events`.
   */
  attachViewport: (events: Channel<ViewportEvent>) =>
    __TAURI_INVOKE<RenderViewportId>(ERenderCommand.ATTACH_VIEWPORT, { events }),
  /** Resets or dollies a viewport's camera. */
  commandCamera: (viewport: RenderViewportId, command: WorldCameraCommand) =>
    __TAURI_INVOKE<void>(ERenderCommand.COMMAND_CAMERA, { viewport, command }),
  /** Applies settings to every native viewport. */
  configure: (settings: RenderSettings) => __TAURI_INVOKE<void>(ERenderCommand.CONFIGURE, { settings }),
  /** Returns the frame costs a viewport last reported in a `Frame` event, for polling; null before its first report. */
  describeFrame: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<RenderFrameReport | null>(ERenderCommand.DESCRIBE_FRAME, { viewport }),
  /** Returns the versions of the graphics libraries shipped with the renderer; currently only the DLSS runtime. */
  describeLibraries: () => __TAURI_INVOKE<RenderLibraries>(ERenderCommand.DESCRIBE_LIBRARIES),
  /** Returns the load progress of the level a viewport was last asked to show, for polling; null before its view is made. */
  describeLoad: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<RenderLoadReport | null>(ERenderCommand.DESCRIBE_LOAD, { viewport }),
  /**
   * Returns the renderer's GPU memory with its allocator's reserve and named allocations; fails while no renderer runs.
   *
   * Null while the renderer runs without a GPU. Walking the allocator adds 0.3 ms to the frame it runs in, so frame
   * reports carry only the totals.
   */
  describeMemory: () => __TAURI_INVOKE<RenderMemoryReport | null>(ERenderCommand.DESCRIBE_MEMORY),
  /**
   * Returns what a viewport's level could not draw: drawables the packer left out, and unread sectors and spawned
   * models.
   */
  describeFindings: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<WorldLevelFindings>(ERenderCommand.DESCRIBE_FINDINGS, { viewport }),
  /** Returns the load result of every texture a viewport's level samples. */
  describeTextureLoads: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<Array<RenderTextureReport>>(ERenderCommand.DESCRIBE_TEXTURE_LOADS, { viewport }),
  /** Stops drawing a viewport; the GPU stops a few seconds after the last viewport and retain are gone. */
  detachViewport: (viewport: RenderViewportId) => __TAURI_INVOKE<void>(ERenderCommand.DETACH_VIEWPORT, { viewport }),
  /**
   * Starts the renderer's GPU and keeps it running for the calling window's page, so later viewports draw at once.
   *
   * The retain lasts until it is released, the page reloads or the window closes.
   */
  retain: () => __TAURI_INVOKE<RenderRetainId>(ERenderCommand.RETAIN),
  /**
   * Lists the graphics backends the renderer can draw with on this machine, each with its GPU.
   *
   * Each backend is probed off the render thread.
   */
  listBackends: () => __TAURI_INVOKE<Array<RenderBackendAvailability>>(ERenderCommand.LIST_BACKENDS),
  /**
   * Plays the sound of the scene a viewport shows, heard from its camera; every other scene is silent.
   *
   * The page passes the active pane of the focused window.
   */
  listenViewport: (viewport: RenderViewportId) => __TAURI_INVOKE<void>(ERenderCommand.LISTEN_VIEWPORT, { viewport }),
  /**
   * Returns a spawned object's bounding sphere in a viewport's level: centre, then radius, in renderer space.
   *
   * Null until the object's model is drawn.
   */
  locateSpawnObject: (viewport: RenderViewportId, object: number) =>
    __TAURI_INVOKE<[number | null, number | null, number | null, number | null] | null>(
      ERenderCommand.LOCATE_SPAWN_OBJECT,
      { viewport, object }
    ),
  /** Puts a message on a Tracy capture's timeline; does nothing in a build without Tracy. */
  markProfile: (text: string) => __TAURI_INVOKE<void>(ERenderCommand.MARK_PROFILE, { text }),
  /** Counts what each shader table entry of a viewport's level draws across the resident sectors. */
  measureSurfaces: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<Array<WorldSurfaceGeometry>>(ERenderCommand.MEASURE_SURFACES, { viewport }),
  /** Returns what a viewport's level draws under a point, or null; glass counts as a hit unless the request skips it. */
  pick: (viewport: RenderViewportId, request: RenderPickRequest) =>
    __TAURI_INVOKE<RenderLevelHit | null>(ERenderCommand.PICK, { viewport, request }),
  /** Poses the skinned models of a viewport. */
  poseModel: (viewport: RenderViewportId, pose: WorldModelPose) =>
    __TAURI_INVOKE<void>(ERenderCommand.POSE_MODEL, { viewport, pose }),
  /** Plays a weather ambient effect near a viewport's camera at once, ending the current one; none plays indoors. */
  playAmbientEffect: (viewport: RenderViewportId) =>
    __TAURI_INVOKE<void>(ERenderCommand.PLAY_AMBIENT_EFFECT, { viewport }),
  /** Plays a weather in a viewport's level: a cycle by name, a keyframe set by hand, or none. */
  playWeather: (viewport: RenderViewportId, play: WorldWeatherPlay, transition: EWorldWeatherTransition) =>
    __TAURI_INVOKE<void>(ERenderCommand.PLAY_WEATHER, { viewport, play, transition }),
  /** Plays a weather effect over a viewport's cycle from its current time; null ends the current effect. */
  playWeatherEffect: (viewport: RenderViewportId, name: string | null) =>
    __TAURI_INVOKE<void>(ERenderCommand.PLAY_WEATHER_EFFECT, { viewport, name }),
  /**
   * Releases a retain taken by the calling window's page; another window's retain is left alone.
   *
   * The GPU stops a few seconds after the last retain and viewport are gone.
   */
  releaseRetain: (retain: RenderRetainId) => __TAURI_INVOKE<void>(ERenderCommand.RELEASE_RETAIN, { retain }),
  /** Writes a viewport's next presented frame to a PNG file, as the renderer drew it, without what covers it on screen. */
  saveCapture: (viewport: RenderViewportId, path: string) =>
    __TAURI_INVOKE<null>(ERenderCommand.SAVE_CAPTURE, { viewport, path }),
  /** Moves a viewport's weather to a time of day, in seconds since midnight, ending the current effect. */
  seekWeather: (viewport: RenderViewportId, time: number | null) =>
    __TAURI_INVOKE<void>(ERenderCommand.SEEK_WEATHER, { viewport, time }),
  /** Sends a viewport one input gesture the page received over it. */
  sendInput: (viewport: RenderViewportId, event: WorldInputEvent) =>
    __TAURI_INVOKE<void>(ERenderCommand.SEND_INPUT, { viewport, event }),
  /** Sets a viewport's camera; setting the same start again keeps the position the camera has moved to. */
  setCamera: (viewport: RenderViewportId, camera: WorldCamera) =>
    __TAURI_INVOKE<void>(ERenderCommand.SET_CAMERA, { viewport, camera }),
  /**
   * Sets the helpers drawn over a viewport's frame, at once or from the first frame that shows `scene`.
   *
   * `scene` is a scene number from a load report; it keeps helpers sized for a new model off the model before it.
   */
  setOverlays: (viewport: RenderViewportId, overlays: Array<RenderOverlay>, scene: number | null) =>
    __TAURI_INVOKE<void>(ERenderCommand.SET_OVERLAYS, { viewport, overlays, scene }),
  /** Marks the selected part of a viewport's level, or clears the selection. */
  setSelection: (viewport: RenderViewportId, selection: RenderSelection | null) =>
    __TAURI_INVOKE<void>(ERenderCommand.SET_SELECTION, { viewport, selection }),
  /** Sets the options a viewport draws its scene with. */
  setViewOptions: (viewport: RenderViewportId, options: RenderViewOptions) =>
    __TAURI_INVOKE<void>(ERenderCommand.SET_VIEW_OPTIONS, { viewport, options }),
  /** Moves a viewport to its element's current place and sets what the page shows around it. */
  setViewportLayout: (viewport: RenderViewportId, layout: RenderViewportLayout) =>
    __TAURI_INVOKE<void>(ERenderCommand.SET_VIEWPORT_LAYOUT, { viewport, layout }),
  /** Sets how a viewport's weather clock runs. */
  setWeatherControl: (viewport: RenderViewportId, control: WorldWeatherControl) =>
    __TAURI_INVOKE<void>(ERenderCommand.SET_WEATHER_CONTROL, { viewport, control }),
  /** Sets which parts of a viewport's world play: rain, lightning, wind, campfires, ambient effects and spawn groups. */
  setWorldToggles: (viewport: RenderViewportId, toggles: WorldToggles) =>
    __TAURI_INVOKE<void>(ERenderCommand.SET_WORLD_TOGGLES, { viewport, toggles }),
  /**
   * Advances every scene's clock by `seconds` per frame from the next frame on, regardless of the real frame time.
   *
   * Null returns to real time.
   */
  stepClock: (seconds: number | null) => __TAURI_INVOKE<null>(ERenderCommand.STEP_CLOCK, { seconds }),
  /**
   * Reports the GPU every viewport is drawn on and its capabilities, now and on every change; null while no GPU runs.
   *
   * It replaces the earlier watch of the calling window's page, and ends when the page reloads or the window closes.
   */
  watchDevice: (device: Channel<RenderDeviceReport | null>) =>
    __TAURI_INVOKE<void>(ERenderCommand.WATCH_DEVICE, { device }),
};

/** What each command of the `render` plugin takes and resolves to, keyed by its wire name. */
export interface IRenderCommandSignatures {
  [ERenderCommand.ATTACH_VIEWPORT]: IIpcCommandSignature<typeof renderCommands.attachViewport, ["events"]>;
  [ERenderCommand.COMMAND_CAMERA]: IIpcCommandSignature<typeof renderCommands.commandCamera, ["viewport", "command"]>;
  [ERenderCommand.CONFIGURE]: IIpcCommandSignature<typeof renderCommands.configure, ["settings"]>;
  [ERenderCommand.DESCRIBE_FRAME]: IIpcCommandSignature<typeof renderCommands.describeFrame, ["viewport"]>;
  [ERenderCommand.DESCRIBE_LIBRARIES]: IIpcCommandSignature<typeof renderCommands.describeLibraries, []>;
  [ERenderCommand.DESCRIBE_LOAD]: IIpcCommandSignature<typeof renderCommands.describeLoad, ["viewport"]>;
  [ERenderCommand.DESCRIBE_MEMORY]: IIpcCommandSignature<typeof renderCommands.describeMemory, []>;
  [ERenderCommand.DESCRIBE_FINDINGS]: IIpcCommandSignature<typeof renderCommands.describeFindings, ["viewport"]>;
  [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: IIpcCommandSignature<
    typeof renderCommands.describeTextureLoads,
    ["viewport"]
  >;
  [ERenderCommand.DETACH_VIEWPORT]: IIpcCommandSignature<typeof renderCommands.detachViewport, ["viewport"]>;
  [ERenderCommand.RETAIN]: IIpcCommandSignature<typeof renderCommands.retain, []>;
  [ERenderCommand.LIST_BACKENDS]: IIpcCommandSignature<typeof renderCommands.listBackends, []>;
  [ERenderCommand.LISTEN_VIEWPORT]: IIpcCommandSignature<typeof renderCommands.listenViewport, ["viewport"]>;
  [ERenderCommand.LOCATE_SPAWN_OBJECT]: IIpcCommandSignature<
    typeof renderCommands.locateSpawnObject,
    ["viewport", "object"]
  >;
  [ERenderCommand.MARK_PROFILE]: IIpcCommandSignature<typeof renderCommands.markProfile, ["text"]>;
  [ERenderCommand.MEASURE_SURFACES]: IIpcCommandSignature<typeof renderCommands.measureSurfaces, ["viewport"]>;
  [ERenderCommand.PICK]: IIpcCommandSignature<typeof renderCommands.pick, ["viewport", "request"]>;
  [ERenderCommand.POSE_MODEL]: IIpcCommandSignature<typeof renderCommands.poseModel, ["viewport", "pose"]>;
  [ERenderCommand.PLAY_AMBIENT_EFFECT]: IIpcCommandSignature<typeof renderCommands.playAmbientEffect, ["viewport"]>;
  [ERenderCommand.PLAY_WEATHER]: IIpcCommandSignature<
    typeof renderCommands.playWeather,
    ["viewport", "play", "transition"]
  >;
  [ERenderCommand.PLAY_WEATHER_EFFECT]: IIpcCommandSignature<
    typeof renderCommands.playWeatherEffect,
    ["viewport", "name"]
  >;
  [ERenderCommand.RELEASE_RETAIN]: IIpcCommandSignature<typeof renderCommands.releaseRetain, ["retain"]>;
  [ERenderCommand.SAVE_CAPTURE]: IIpcCommandSignature<typeof renderCommands.saveCapture, ["viewport", "path"]>;
  [ERenderCommand.SEEK_WEATHER]: IIpcCommandSignature<typeof renderCommands.seekWeather, ["viewport", "time"]>;
  [ERenderCommand.SEND_INPUT]: IIpcCommandSignature<typeof renderCommands.sendInput, ["viewport", "event"]>;
  [ERenderCommand.SET_CAMERA]: IIpcCommandSignature<typeof renderCommands.setCamera, ["viewport", "camera"]>;
  [ERenderCommand.SET_OVERLAYS]: IIpcCommandSignature<
    typeof renderCommands.setOverlays,
    ["viewport", "overlays", "scene"]
  >;
  [ERenderCommand.SET_SELECTION]: IIpcCommandSignature<typeof renderCommands.setSelection, ["viewport", "selection"]>;
  [ERenderCommand.SET_VIEW_OPTIONS]: IIpcCommandSignature<
    typeof renderCommands.setViewOptions,
    ["viewport", "options"]
  >;
  [ERenderCommand.SET_VIEWPORT_LAYOUT]: IIpcCommandSignature<
    typeof renderCommands.setViewportLayout,
    ["viewport", "layout"]
  >;
  [ERenderCommand.SET_WEATHER_CONTROL]: IIpcCommandSignature<
    typeof renderCommands.setWeatherControl,
    ["viewport", "control"]
  >;
  [ERenderCommand.SET_WORLD_TOGGLES]: IIpcCommandSignature<
    typeof renderCommands.setWorldToggles,
    ["viewport", "toggles"]
  >;
  [ERenderCommand.STEP_CLOCK]: IIpcCommandSignature<typeof renderCommands.stepClock, ["seconds"]>;
  [ERenderCommand.WATCH_DEVICE]: IIpcCommandSignature<typeof renderCommands.watchDevice, ["device"]>;
}
