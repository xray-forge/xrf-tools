// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { SessionRestore } from "#/types/xrf-editor-core";
import {
  ETextureCatalogMode,
  TextureBuildOutcome,
  TextureCatalog,
  TextureContent,
  TextureDescription,
  TextureDocumentOpened,
  TextureEncodingComparison,
  TextureMakeBumpOutcome,
  TextureMaterialSummary,
  TextureSaveAsOutcome,
  TextureSaveAsPlan,
  TextureSaveOutcome,
  TexturesBuildRequest,
  TexturesCompareRequest,
  TexturesMakeBumpRequest,
  TexturesOpenDocumentRequest,
  TextureSource,
  TexturesPlanSaveAsRequest,
  TexturesSaveAsRequest,
  TexturesSaveRequest,
  TexturesShowRequest,
  TextureVocabulary,
} from "#/types/xrf-editor-textures";
import { JobProgress } from "#/types/xrf-job";
import { RenderViewportId } from "#/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `textures` plugin. */
export enum ETexturesCommand {
  BUILD_FROM_SOURCE = "plugin:textures|build_from_source",
  CLOSE_BROWSE = "plugin:textures|close_browse",
  CLOSE_DOCUMENT = "plugin:textures|close_document",
  COMPARE_ENCODINGS = "plugin:textures|compare_encodings",
  DESCRIBE = "plugin:textures|describe",
  DESCRIBE_CATALOG = "plugin:textures|describe_catalog",
  GET_VOCABULARY = "plugin:textures|get_vocabulary",
  MAKE_BUMP = "plugin:textures|make_bump",
  OPEN_DOCUMENT = "plugin:textures|open_document",
  OPEN_BROWSE = "plugin:textures|open_browse",
  PLAN_SAVE_AS = "plugin:textures|plan_save_as",
  RESTORE_BROWSE = "plugin:textures|restore_browse",
  RETAIN_CONTENTS = "plugin:textures|retain_contents",
  SAVE = "plugin:textures|save",
  SAVE_AS = "plugin:textures|save_as",
  SHOW_TEXTURE = "plugin:textures|show_texture",
}

/** Commands */
export const texturesCommands = {
  /** Rebuild a texture from a source image, the way its descriptor says to. */
  buildFromSource: (request: TexturesBuildRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureBuildOutcome>(ETexturesCommand.BUILD_FROM_SOURCE, { request, jobId, progress }),
  /** Close the listings `session_ids` name, committed or opening. */
  closeBrowse: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(ETexturesCommand.CLOSE_BROWSE, { sessionIds }),
  /** Close the documents `session_ids` name, letting the pixels and encodes they keep go. */
  closeDocument: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ETexturesCommand.CLOSE_DOCUMENT, { sessionIds }),
  /** Weigh every candidate format against one reading of a document's texture, and keep the encodes with it. */
  compareEncodings: (request: TexturesCompareRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureEncodingComparison>(ETexturesCommand.COMPARE_ENCODINGS, { request, jobId, progress }),
  /** Describe one texture: its file, its descriptor as the engine reads it, and the pair the engine binds. */
  describe: (source: TextureSource, roots: XrayRoots) =>
    __TAURI_INVOKE<TextureDescription>(ETexturesCommand.DESCRIBE, { source, roots }),
  /** Read every descriptor the roots hold and say what each makes of its texture. */
  describeCatalog: (roots: XrayRoots) =>
    __TAURI_INVOKE<Array<TextureMaterialSummary>>(ETexturesCommand.DESCRIBE_CATALOG, { roots }),
  /** The names the SDK gives the numbers a descriptor stores. */
  getVocabulary: () => __TAURI_INVOKE<TextureVocabulary>(ETexturesCommand.GET_VOCABULARY),
  /** Generate the `_bump` and `_bump#` pair a bumped surface binds, from a height map. */
  makeBump: (request: TexturesMakeBumpRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureMakeBumpOutcome>(ETexturesCommand.MAKE_BUMP, { request, jobId, progress }),
  /** Open a document of one texture, which keeps what is weighed of it until the editor lets it go. */
  openDocument: (request: TexturesOpenDocumentRequest) =>
    __TAURI_INVOKE<TextureDocumentOpened>(ETexturesCommand.OPEN_DOCUMENT, { request }),
  /** Open a root set and list every texture it holds, read fresh as an open a person makes is. */
  openBrowse: (sessionId: SessionId, roots: XrayRoots, mode: ETextureCatalogMode) =>
    __TAURI_INVOKE<SessionSnapshot<TextureCatalog>>(ETexturesCommand.OPEN_BROWSE, { sessionId, roots, mode }),
  /** Say what a Save as under a given name would write, without writing; the dialog shows this plan. */
  planSaveAs: (request: TexturesPlanSaveAsRequest) =>
    __TAURI_INVOKE<TextureSaveAsPlan>(ETexturesCommand.PLAN_SAVE_AS, { request }),
  /** The listing `tool` browses in the asking window, the newest it opened, or null when it holds none. */
  restoreBrowse: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<TextureCatalog>>(ETexturesCommand.RESTORE_BROWSE, { tool }),
  /**
   * Tell a document which of its contents the page still reaches, through its steps, its edits and what the files say,
   * letting go of the pixels kept for readings none of them is made of.
   */
  retainContents: (documentId: SessionId, contents: Array<TextureContent>) =>
    __TAURI_INVOKE<null>(ETexturesCommand.RETAIN_CONTENTS, { documentId, contents }),
  /**
   * Write one node's descriptor, and the base texture with it where what it holds changed: made of what the texture's
   * document keeps and written over that texture, whose descriptor the request has to name. One commit, all or none.
   */
  save: (request: TexturesSaveRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureSaveOutcome>(ETexturesCommand.SAVE, { request, jobId, progress }),
  /**
   * Save a texture, as edited, under a new name: its texture, descriptor and bump pair, the texture holding what was
   * changed of it. The original is not changed.
   */
  saveAs: (request: TexturesSaveAsRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureSaveAsOutcome>(ETexturesCommand.SAVE_AS, { request, jobId, progress }),
  /**
   * Draw a texture laid on a body in a viewport, its files read by the renderer; no request draws none. Answers the
   * scene drawn, which the viewport's load reports name, or none.
   */
  showTexture: (viewport: RenderViewportId, request: TexturesShowRequest | null) =>
    __TAURI_INVOKE<number | null>(ETexturesCommand.SHOW_TEXTURE, { viewport, request }),
};

/** What each command of the `textures` plugin takes and resolves to, keyed by its wire name. */
export interface ITexturesCommandSignatures {
  [ETexturesCommand.BUILD_FROM_SOURCE]: IIpcCommandSignature<
    typeof texturesCommands.buildFromSource,
    ["request", "jobId", "progress"]
  >;
  [ETexturesCommand.CLOSE_BROWSE]: IIpcCommandSignature<typeof texturesCommands.closeBrowse, ["sessionIds"]>;
  [ETexturesCommand.CLOSE_DOCUMENT]: IIpcCommandSignature<typeof texturesCommands.closeDocument, ["sessionIds"]>;
  [ETexturesCommand.COMPARE_ENCODINGS]: IIpcCommandSignature<
    typeof texturesCommands.compareEncodings,
    ["request", "jobId", "progress"]
  >;
  [ETexturesCommand.DESCRIBE]: IIpcCommandSignature<typeof texturesCommands.describe, ["source", "roots"]>;
  [ETexturesCommand.DESCRIBE_CATALOG]: IIpcCommandSignature<typeof texturesCommands.describeCatalog, ["roots"]>;
  [ETexturesCommand.GET_VOCABULARY]: IIpcCommandSignature<typeof texturesCommands.getVocabulary, []>;
  [ETexturesCommand.MAKE_BUMP]: IIpcCommandSignature<
    typeof texturesCommands.makeBump,
    ["request", "jobId", "progress"]
  >;
  [ETexturesCommand.OPEN_DOCUMENT]: IIpcCommandSignature<typeof texturesCommands.openDocument, ["request"]>;
  [ETexturesCommand.OPEN_BROWSE]: IIpcCommandSignature<
    typeof texturesCommands.openBrowse,
    ["sessionId", "roots", "mode"]
  >;
  [ETexturesCommand.PLAN_SAVE_AS]: IIpcCommandSignature<typeof texturesCommands.planSaveAs, ["request"]>;
  [ETexturesCommand.RESTORE_BROWSE]: IIpcCommandSignature<typeof texturesCommands.restoreBrowse, ["tool"]>;
  [ETexturesCommand.RETAIN_CONTENTS]: IIpcCommandSignature<
    typeof texturesCommands.retainContents,
    ["documentId", "contents"]
  >;
  [ETexturesCommand.SAVE]: IIpcCommandSignature<typeof texturesCommands.save, ["request", "jobId", "progress"]>;
  [ETexturesCommand.SAVE_AS]: IIpcCommandSignature<typeof texturesCommands.saveAs, ["request", "jobId", "progress"]>;
  [ETexturesCommand.SHOW_TEXTURE]: IIpcCommandSignature<typeof texturesCommands.showTexture, ["viewport", "request"]>;
}
