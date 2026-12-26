// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { AssetSource, SessionRestore } from "#/types/xrf-editor-core";
import { SelectedVisualDescription, VisualsMeasureModelRequest } from "#/types/xrf-editor-visuals";
import { Sphere } from "#/types/xrf-math";
import { RenderObjectCapture, RenderViewportId } from "#/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";
import { VisualMotionBake } from "#/types/xrf-visual";

/** The wire name of every command of the `visuals` plugin. */
export enum EVisualsCommand {
  CLOSE_BROWSE = "plugin:visuals|close_browse",
  CLOSE_MODEL = "plugin:visuals|close_model",
  CLOSE_MOTION = "plugin:visuals|close_motion",
  DESCRIBE_MOTION = "plugin:visuals|describe_motion",
  LIST_MOTIONS = "plugin:visuals|list_motions",
  MEASURE_MODEL = "plugin:visuals|measure_model",
  OPEN_BROWSE = "plugin:visuals|open_browse",
  OPEN_MODEL = "plugin:visuals|open_model",
  OPEN_MOTION = "plugin:visuals|open_motion",
  RESTORE_BROWSE = "plugin:visuals|restore_browse",
  RESTORE_MODEL = "plugin:visuals|restore_model",
  SAVE_ICON = "plugin:visuals|save_icon",
  SHOW_MODEL = "plugin:visuals|show_model",
}

/** Commands */
export const visualsCommands = {
  /** Closes the browses of `session_ids`, open or still opening. */
  closeBrowse: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EVisualsCommand.CLOSE_BROWSE, { sessionIds }),
  /** Closes the models of `session_ids`, open or still opening; a closed one refuses reads. */
  closeModel: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EVisualsCommand.CLOSE_MODEL, { sessionIds }),
  /** Closes the posed motions of `session_ids`, open or still opening. */
  closeMotion: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EVisualsCommand.CLOSE_MOTION, { sessionIds }),
  /** Returns the frames, bones and length of one of the open visual's motions, without posing it; read on the pool. */
  describeMotion: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<VisualMotionBake>>(EVisualsCommand.DESCRIBE_MOTION, { sessionId, name }),
  /**
   * Lists the names of every motion the open visual can play, read on the pool.
   *
   * The list is separate from `open_model` because it reads each referenced animation file, about 50 ms each against a
   * 70 ms open. The open already tells from the references whether the visual animates.
   */
  listMotions: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<Array<string>>>(EVisualsCommand.LIST_MOTIONS, { sessionId }),
  /**
   * Measures the bounding sphere of the open model as it stands, in renderer space; null when every part is hidden.
   *
   * It is measured on the pool.
   */
  measureModel: (request: VisualsMeasureModelRequest) =>
    __TAURI_INVOKE<SessionSnapshot<Sphere | null>>(EVisualsCommand.MEASURE_MODEL, { request }),
  /** Opens a browse of the given roots, under a session independent of the opened models. */
  openBrowse: (sessionId: SessionId, roots: XrayRoots) =>
    __TAURI_INVOKE<SessionSnapshot<XrayRoots>>(EVisualsCommand.OPEN_BROWSE, { sessionId, roots }),
  /** Opens a visual and returns its contents with every declared reference resolved; read on the pool. */
  openModel: (sessionId: SessionId, source: AssetSource, roots: XrayRoots) =>
    __TAURI_INVOKE<SessionSnapshot<SelectedVisualDescription>>(EVisualsCommand.OPEN_MODEL, {
      sessionId,
      source,
      roots,
    }),
  /**
   * Poses the open visual by one of its motions and returns the motion's description; baked on the pool.
   *
   * The posed motion is a session of its own, `motion_id`.
   */
  openMotion: (sessionId: SessionId, motionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<VisualMotionBake>>(EVisualsCommand.OPEN_MOTION, { sessionId, motionId, name }),
  /** Returns the newest roots `tool` browses in the calling window. */
  restoreBrowse: (tool: string) => __TAURI_INVOKE<SessionRestore<XrayRoots>>(EVisualsCommand.RESTORE_BROWSE, { tool }),
  /** Returns the newest model `tool` opened in the calling window, under its original session. */
  restoreModel: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SelectedVisualDescription>>(EVisualsCommand.RESTORE_MODEL, { tool }),
  /**
   * Draws an icon of the model a viewport shows and writes it to `path`: a texture for a texture file name, else a PNG.
   *
   * The picture is the one the `capture_icon` route returns for the same request. An icon written into an open directory
   * is visible to its next read.
   */
  saveIcon: (viewport: RenderViewportId, capture: RenderObjectCapture, path: string) =>
    __TAURI_INVOKE<null>(EVisualsCommand.SAVE_ICON, { viewport, capture, path }),
  /**
   * Shows the open model in a viewport, or clears the viewport for a null session, and returns the scene drawn.
   *
   * `detail` runs from 0, the finest level, to 1, the coarsest. The viewport's load reports carry the returned scene
   * number, which is null when nothing is shown. The model's tree supplies the shader overrides. A slower earlier
   * request never replaces a later one.
   */
  showModel: (viewport: RenderViewportId, sessionId: SessionId | null, detail: number | null) =>
    __TAURI_INVOKE<number | null>(EVisualsCommand.SHOW_MODEL, { viewport, sessionId, detail }),
};

/** What each command of the `visuals` plugin takes and resolves to, keyed by its wire name. */
export interface IVisualsCommandSignatures {
  [EVisualsCommand.CLOSE_BROWSE]: IIpcCommandSignature<typeof visualsCommands.closeBrowse, ["sessionIds"]>;
  [EVisualsCommand.CLOSE_MODEL]: IIpcCommandSignature<typeof visualsCommands.closeModel, ["sessionIds"]>;
  [EVisualsCommand.CLOSE_MOTION]: IIpcCommandSignature<typeof visualsCommands.closeMotion, ["sessionIds"]>;
  [EVisualsCommand.DESCRIBE_MOTION]: IIpcCommandSignature<typeof visualsCommands.describeMotion, ["sessionId", "name"]>;
  [EVisualsCommand.LIST_MOTIONS]: IIpcCommandSignature<typeof visualsCommands.listMotions, ["sessionId"]>;
  [EVisualsCommand.MEASURE_MODEL]: IIpcCommandSignature<typeof visualsCommands.measureModel, ["request"]>;
  [EVisualsCommand.OPEN_BROWSE]: IIpcCommandSignature<typeof visualsCommands.openBrowse, ["sessionId", "roots"]>;
  [EVisualsCommand.OPEN_MODEL]: IIpcCommandSignature<
    typeof visualsCommands.openModel,
    ["sessionId", "source", "roots"]
  >;
  [EVisualsCommand.OPEN_MOTION]: IIpcCommandSignature<
    typeof visualsCommands.openMotion,
    ["sessionId", "motionId", "name"]
  >;
  [EVisualsCommand.RESTORE_BROWSE]: IIpcCommandSignature<typeof visualsCommands.restoreBrowse, ["tool"]>;
  [EVisualsCommand.RESTORE_MODEL]: IIpcCommandSignature<typeof visualsCommands.restoreModel, ["tool"]>;
  [EVisualsCommand.SAVE_ICON]: IIpcCommandSignature<typeof visualsCommands.saveIcon, ["viewport", "capture", "path"]>;
  [EVisualsCommand.SHOW_MODEL]: IIpcCommandSignature<
    typeof visualsCommands.showModel,
    ["viewport", "sessionId", "detail"]
  >;
}
