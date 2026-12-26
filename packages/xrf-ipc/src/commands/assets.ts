// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { AssetChangeEvent } from "#/types/xrf-editor-core";
import { XrayEngineResolution } from "#/types/xrf-engine-target";
import { EXrayAssetType, XrayAsset, XrayRevision, XrayRootProbe, XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `assets` plugin. */
export enum EAssetsCommand {
  COMMIT_TEXT = "plugin:assets|commit_text",
  DETECT_ENGINE = "plugin:assets|detect_engine",
  LIST_ASSETS = "plugin:assets|list_assets",
  PROBE_ROOT = "plugin:assets|probe_root",
  SUBSCRIBE_CHANGES = "plugin:assets|subscribe_changes",
}

/** Commands */
export const assetsCommands = {
  /**
   * Commits one text file of the roots as an editor's save does, and returns the new project revision.
   *
   * It lets a development driver change files no editor writes yet; a release build refuses it.
   */
  commitText: (roots: XrayRoots, logicalPath: string, text: string) =>
    __TAURI_INVOKE<XrayRevision>(EAssetsCommand.COMMIT_TEXT, { roots, logicalPath, text }),
  /** Detects the engine the roots target, as an open with automatic detection does. */
  detectEngine: (roots: XrayRoots) => __TAURI_INVOKE<XrayEngineResolution>(EAssetsCommand.DETECT_ENGINE, { roots }),
  /** Lists every asset of one kind in the roots, without shadowed copies. The first listing mounts the roots. */
  listAssets: (roots: XrayRoots, kind: EXrayAssetType) =>
    __TAURI_INVOKE<Array<XrayAsset>>(EAssetsCommand.LIST_ASSETS, { roots, kind }),
  /** Describes the kind of root at a path by scanning its directory, without mounting it. */
  probeRoot: (path: string) => __TAURI_INVOKE<XrayRootProbe>(EAssetsCommand.PROBE_ROOT, { path }),
  /** Sends every later commit to `changes`: the new project revision and its effect on each open session. */
  subscribeChanges: (changes: Channel<AssetChangeEvent>) =>
    __TAURI_INVOKE<void>(EAssetsCommand.SUBSCRIBE_CHANGES, { changes }),
};

/** What each command of the `assets` plugin takes and resolves to, keyed by its wire name. */
export interface IAssetsCommandSignatures {
  [EAssetsCommand.COMMIT_TEXT]: IIpcCommandSignature<
    typeof assetsCommands.commitText,
    ["roots", "logicalPath", "text"]
  >;
  [EAssetsCommand.DETECT_ENGINE]: IIpcCommandSignature<typeof assetsCommands.detectEngine, ["roots"]>;
  [EAssetsCommand.LIST_ASSETS]: IIpcCommandSignature<typeof assetsCommands.listAssets, ["roots", "kind"]>;
  [EAssetsCommand.PROBE_ROOT]: IIpcCommandSignature<typeof assetsCommands.probeRoot, ["path"]>;
  [EAssetsCommand.SUBSCRIBE_CHANGES]: IIpcCommandSignature<typeof assetsCommands.subscribeChanges, ["changes"]>;
}
