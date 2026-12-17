// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { AssetSource, SessionRestore } from "#/types/xrf-editor-core";
import { SelectedVisualDescription, VisualsMeasureModelRequest } from "#/types/xrf-editor-visuals";
import { IconRenderConfig } from "#/types/xrf-icon-renderer";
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
  READ_ICON_RENDER = "plugin:visuals|read_icon_render",
  RESTORE_BROWSE = "plugin:visuals|restore_browse",
  RESTORE_MODEL = "plugin:visuals|restore_model",
  SAVE_ICON = "plugin:visuals|save_icon",
  SHOW_MODEL = "plugin:visuals|show_model",
  WRITE_ICON_SECTION = "plugin:visuals|write_icon_section",
}

/** Commands */
export const visualsCommands = {
  /** Close the browses `session_ids` name, committed or opening. */
  closeBrowse: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EVisualsCommand.CLOSE_BROWSE, { sessionIds }),
  /** Close the models `session_ids` name, committed or opening; a closed one answers no read. */
  closeModel: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EVisualsCommand.CLOSE_MODEL, { sessionIds }),
  /** Close the posed motions `session_ids` name, committed or opening. */
  closeMotion: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EVisualsCommand.CLOSE_MOTION, { sessionIds }),
  /**
   * Describe one of the open visual's motions as a pose of it would hold it, its frames, bones and length, posing none;
   * read on the pool.
   */
  describeMotion: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<VisualMotionBake>>(EVisualsCommand.DESCRIBE_MOTION, { sessionId, name }),
  /**
   * Every motion the open visual can play, by name, read on the pool.
   *
   * Asked for rather than returned by `open_model`, because naming them means reading each animation file the visual
   * references - about fifty milliseconds each against a seventy millisecond open. The viewer already knows whether a
   * visual animates at all, from its references, so nothing needs this until something is about to play one.
   */
  listMotions: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<Array<string>>>(EVisualsCommand.LIST_MOTIONS, { sessionId }),
  /**
   * Measure the sphere the open model is drawn within as it stands, in renderer space, or none where every part of it is
   * hidden; measured on the pool.
   */
  measureModel: (request: VisualsMeasureModelRequest) =>
    __TAURI_INVOKE<SessionSnapshot<Sphere | null>>(EVisualsCommand.MEASURE_MODEL, { request }),
  /** Remember the browsed roots under an identity independent from the selected model. */
  openBrowse: (sessionId: SessionId, roots: XrayRoots) =>
    __TAURI_INVOKE<SessionSnapshot<XrayRoots>>(EVisualsCommand.OPEN_BROWSE, { sessionId, roots }),
  /** Select a visual and return what it contains, with every reference it declares resolved, read on the pool. */
  openModel: (sessionId: SessionId, source: AssetSource, roots: XrayRoots) =>
    __TAURI_INVOKE<SessionSnapshot<SelectedVisualDescription>>(EVisualsCommand.OPEN_MODEL, {
      sessionId,
      source,
      roots,
    }),
  /**
   * Pose the open visual through one of its motions, held as `motion_id`, an opening of the viewer's own, and report
   * what came out; baked on the pool.
   */
  openMotion: (sessionId: SessionId, motionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<VisualMotionBake>>(EVisualsCommand.OPEN_MOTION, { sessionId, motionId, name }),
  /**
   * How the configs of `roots` draw the icon of the item `section` from a model, as its category is where they keep it
   * from that, read afresh from disk on the pool.
   */
  readIconRender: (roots: XrayRoots, section: string) =>
    __TAURI_INVOKE<IconRenderConfig>(EVisualsCommand.READ_ICON_RENDER, { roots, section }),
  /** The roots `tool` browses in the asking window, the newest it opened. */
  restoreBrowse: (tool: string) => __TAURI_INVOKE<SessionRestore<XrayRoots>>(EVisualsCommand.RESTORE_BROWSE, { tool }),
  /** The model `tool` holds in the asking window, the newest it opened, with its exact geometry identity. */
  restoreModel: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SelectedVisualDescription>>(EVisualsCommand.RESTORE_MODEL, { tool }),
  /**
   * Take an icon of the model a viewport shows and write it to a file, a texture where the file is named as one, else a
   * PNG; one landing in an open folder is there for its next read. It is the picture `capture_icon` answers: one request
   * draws one picture.
   */
  saveIcon: (viewport: RenderViewportId, capture: RenderObjectCapture, path: string) =>
    __TAURI_INVOKE<null>(EVisualsCommand.SAVE_ICON, { viewport, capture, path }),
  /**
   * Draw the open model in a viewport, `detail` down its collapse chain, its textures read by the renderer with its
   * tree's shader overrides; no session
   * draws none. Answers the scene drawn, which the viewport's load reports name, or none. Off the main thread, as every
   * show is, its ticket taken first so a model asked for later is never replaced by this one.
   */
  showModel: (viewport: RenderViewportId, sessionId: SessionId | null, detail: number | null) =>
    __TAURI_INVOKE<number | null>(EVisualsCommand.SHOW_MODEL, { viewport, sessionId, detail }),
  /** The section `name` an item's configs draw its icon by as `config` says, for an item to name (`inv_icon_render`). */
  writeIconSection: (name: string, config: IconRenderConfig) =>
    __TAURI_INVOKE<string>(EVisualsCommand.WRITE_ICON_SECTION, { name, config }),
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
  [EVisualsCommand.READ_ICON_RENDER]: IIpcCommandSignature<typeof visualsCommands.readIconRender, ["roots", "section"]>;
  [EVisualsCommand.RESTORE_BROWSE]: IIpcCommandSignature<typeof visualsCommands.restoreBrowse, ["tool"]>;
  [EVisualsCommand.RESTORE_MODEL]: IIpcCommandSignature<typeof visualsCommands.restoreModel, ["tool"]>;
  [EVisualsCommand.SAVE_ICON]: IIpcCommandSignature<typeof visualsCommands.saveIcon, ["viewport", "capture", "path"]>;
  [EVisualsCommand.SHOW_MODEL]: IIpcCommandSignature<
    typeof visualsCommands.showModel,
    ["viewport", "sessionId", "detail"]
  >;
  [EVisualsCommand.WRITE_ICON_SECTION]: IIpcCommandSignature<
    typeof visualsCommands.writeIconSection,
    ["name", "config"]
  >;
}
