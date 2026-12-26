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
  /** Rebuilds a texture from a source image, as its descriptor specifies. */
  buildFromSource: (request: TexturesBuildRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureBuildOutcome>(ETexturesCommand.BUILD_FROM_SOURCE, { request, jobId, progress }),
  /** Closes the browses in `session_ids`, open or still opening. */
  closeBrowse: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(ETexturesCommand.CLOSE_BROWSE, { sessionIds }),
  /** Closes the documents in `session_ids` and releases their pixels and encodes. */
  closeDocument: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ETexturesCommand.CLOSE_DOCUMENT, { sessionIds }),
  /** Encodes a document's texture in every candidate format, compares each with the original, and keeps the encodes. */
  compareEncodings: (request: TexturesCompareRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureEncodingComparison>(ETexturesCommand.COMPARE_ENCODINGS, { request, jobId, progress }),
  /** Describes one texture: its file, its descriptor as the engine reads it, and the pair the engine binds. */
  describe: (source: TextureSource, roots: XrayRoots) =>
    __TAURI_INVOKE<TextureDescription>(ETexturesCommand.DESCRIBE, { source, roots }),
  /** Reads every descriptor in the roots and summarizes each for the texture tree. */
  describeCatalog: (roots: XrayRoots) =>
    __TAURI_INVOKE<Array<TextureMaterialSummary>>(ETexturesCommand.DESCRIBE_CATALOG, { roots }),
  /** Returns the SDK's names for the numbers a descriptor stores. */
  getVocabulary: () => __TAURI_INVOKE<TextureVocabulary>(ETexturesCommand.GET_VOCABULARY),
  /** Generates the `_bump` and `_bump#` pair of a texture from a height map. */
  makeBump: (request: TexturesMakeBumpRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureMakeBumpOutcome>(ETexturesCommand.MAKE_BUMP, { request, jobId, progress }),
  /** Opens a document of one texture, which keeps its comparison results until the editor closes it. */
  openDocument: (request: TexturesOpenDocumentRequest) =>
    __TAURI_INVOKE<TextureDocumentOpened>(ETexturesCommand.OPEN_DOCUMENT, { request }),
  /** Opens a root set and lists its textures, read fresh from disk. */
  openBrowse: (sessionId: SessionId, roots: XrayRoots, mode: ETextureCatalogMode) =>
    __TAURI_INVOKE<SessionSnapshot<TextureCatalog>>(ETexturesCommand.OPEN_BROWSE, { sessionId, roots, mode }),
  /** Returns the files and renames a Save as would write, without writing anything. */
  planSaveAs: (request: TexturesPlanSaveAsRequest) =>
    __TAURI_INVOKE<TextureSaveAsPlan>(ETexturesCommand.PLAN_SAVE_AS, { request }),
  /** Returns the newest catalog `tool` has open in the calling window, or null. */
  restoreBrowse: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<TextureCatalog>>(ETexturesCommand.RESTORE_BROWSE, { tool }),
  /**
   * Releases the document's stored pixels that none of `contents` uses.
   *
   * `contents` lists every content the page can still reach through its undo steps, its edits and the files.
   */
  retainContents: (documentId: SessionId, contents: Array<TextureContent>) =>
    __TAURI_INVOKE<null>(ETexturesCommand.RETAIN_CONTENTS, { documentId, contents }),
  /**
   * Saves a texture's descriptor and, when its content changed, the texture itself, in one commit.
   *
   * The content comes from the texture's open document, which must belong to the descriptor in the request.
   */
  save: (request: TexturesSaveRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureSaveOutcome>(ETexturesCommand.SAVE, { request, jobId, progress }),
  /** Saves a texture with its edits, descriptor and bump pair under a new name, leaving the original unchanged. */
  saveAs: (request: TexturesSaveAsRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TextureSaveAsOutcome>(ETexturesCommand.SAVE_AS, { request, jobId, progress }),
  /**
   * Shows a texture on a body in a viewport, or clears the viewport without a request.
   *
   * Returns the id of the shown scene, which the viewport's load reports carry, or null when nothing was shown.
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
