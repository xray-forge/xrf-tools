import { formatBytes } from "@xrf/format";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { EXrayBumpOutcome, XrayBumpOutcome, XrayMaterialDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { VisualTextureDependency } from "@xrf/ipc/types/xrf-visual";

import { listLocatedAssets } from "@/core/assets/lib/resolution";

/**
 * Totals of a model's textures and bumped materials.
 */
export interface IVisualTextureSummary {
  /** Number of distinct files with a known size, which `bytes` sums. */
  files: number;
  /** Number of references the model declares, resolved or not. */
  references: number;
  /** Number of files the references located, counted per reference; exceeds `files` when submeshes share one. */
  located: number;
  bytes: number;
  /** Number of distinct references whose material declares a bump. */
  bumped: number;
  /** Number of `bumped` references where the engine uses a dummy or placeholder instead of the authored file. */
  degraded: number;
}

/**
 * Sums a model's textures by file and counts its bumped materials by reference.
 *
 * The engine looks up materials by reference, so two submeshes with one texture share a material, and two references to
 * one file do not.
 *
 * @param textures - Descriptors of the model's textures, keyed by logical path.
 * @param dependencies - Texture references of the model, resolved or not.
 * @param materials - Materials of the model, keyed by texture reference.
 */
export function summarizeVisualTextures(
  textures: Record<string, AssetTextureDescriptor>,
  dependencies: Array<VisualTextureDependency>,
  materials: Record<string, XrayMaterialDescriptor> = {}
): IVisualTextureSummary {
  const measured: Set<string> = new Set();
  const declared: Set<string> = new Set();

  let located: number = 0;
  let bumped: number = 0;
  let degraded: number = 0;

  for (const dependency of dependencies) {
    for (const asset of listLocatedAssets(dependency.resolution)) {
      located += 1;

      if (textures[asset.logicalPath]) {
        measured.add(asset.logicalPath);
      }
    }

    if (declared.has(dependency.reference)) {
      continue;
    }

    declared.add(dependency.reference);

    const outcome: XrayBumpOutcome = materials[dependency.reference]?.outcome ?? EXrayBumpOutcome.FLAT;

    if (outcome !== EXrayBumpOutcome.FLAT) {
      bumped += 1;
    }

    if (outcome === EXrayBumpOutcome.DUMMY || outcome === EXrayBumpOutcome.MISSING) {
      degraded += 1;
    }
  }

  let bytes: number = 0;

  for (const path of measured) {
    bytes += textures[path].size;
  }

  return { files: measured.size, references: dependencies.length, located, bytes, bumped, degraded };
}

/**
 * Formats a texture summary as one line.
 *
 * Beyond the file count and size it shows only what applies: the reference total when it differs from the file count,
 * the located references when files are shared, and the bumped and degraded counts.
 *
 * @param summary - Totals to format.
 */
export function describeVisualTextureSummary(summary: IVisualTextureSummary): string {
  const counted: string =
    summary.files === summary.references ? `${summary.files}` : `${summary.files} of ${summary.references}`;
  // Without measured files there is nothing to share.
  const isShared: boolean = summary.files > 0 && summary.located > summary.files;
  const shared: string = isShared ? ` (${summary.located} references)` : "";
  const noun: string = summary.references === 1 ? "texture" : "textures";
  const bumped: string = summary.bumped > 0 ? ` · ${summary.bumped} bumped` : "";
  const degraded: string = summary.degraded > 0 ? `, ${summary.degraded} degraded` : "";

  return `${counted} ${noun} · ${formatBytes(summary.bytes)}${shared}${bumped}${degraded}`;
}
