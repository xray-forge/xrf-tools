import { formatNumber } from "@xrf/format";
import {
  EXrayBumpMode,
  EXrayBumpOutcome,
  EXrayDetailUsage,
  EXrayMaterialDeclaration,
  XrayBumpMode,
  XrayBumpOutcome,
  XrayDetailUsage,
  XrayMaterialBumpInput,
  XrayMaterialDeclaration,
  XrayMaterialDescriptor,
  XrayMaterialDetail,
} from "@xrf/ipc/types/xrf-material-xray-import";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { assertExhaustive, Nullable } from "@xrf/types";

import { describeResolution, getLocatedAsset } from "@/core/assets/lib/resolution";

/**
 * Label and colour of a material's state chip.
 */
export interface IMaterialStateDescriptor {
  label: string;
  color: "default" | "success" | "warning" | "error";
}

/**
 * Describes the bump the renderer draws for a material.
 *
 * @param outcome - Outcome the backend resolved the declaration to.
 * @returns Label and colour of the chip.
 */
export function describeBumpOutcome(outcome: XrayBumpOutcome): IMaterialStateDescriptor {
  switch (outcome) {
    case EXrayBumpOutcome.FLAT:
      return { color: "default", label: "Flat" };

    case EXrayBumpOutcome.BUMPED:
      return { color: "success", label: "Bumped" };

    case EXrayBumpOutcome.DUMMY:
      return { color: "warning", label: "Dummy bump" };

    case EXrayBumpOutcome.MISSING:
      return { color: "error", label: "Bump missing" };

    default:
      return assertExhaustive(outcome);
  }
}

/**
 * Returns the engine's own name of a bump mode.
 */
export function describeBumpMode(mode: XrayBumpMode): string {
  return mode === EXrayBumpMode.PARALLAX ? "Use parallax" : "Use";
}

/**
 * Describes a material's bump declaration, or why the material is flat.
 *
 * @param declaration - Declaration the backend read.
 * @param descriptor - Descriptor file it was read from, or null when none was located.
 * @returns Row text, or null for a material without a descriptor.
 */
export function describeBumpDeclaration(
  declaration: XrayMaterialDeclaration,
  descriptor: Nullable<XrayAsset>
): Nullable<string> {
  const source: string = descriptor ? descriptor.logicalPath : "descriptor";

  switch (declaration.kind) {
    case EXrayMaterialDeclaration.NO_DESCRIPTOR:
      return null;

    case EXrayMaterialDeclaration.UNREADABLE:
      return `${source} could not be read: ${declaration.reason}`;

    case EXrayMaterialDeclaration.TYPE_DISQUALIFIED:
      return declaration.declaredBump
        ? `${source} declares '${declaration.declaredBump}', but its type '${declaration.label}' is skipped by the ` +
            "engine"
        : `${source} has type '${declaration.label}', which the engine skips`;

    case EXrayMaterialDeclaration.NO_BUMP_CHUNK:
      return `${source} carries no bump chunk`;

    case EXrayMaterialDeclaration.DISABLED:
      return `${source} sets bump mode to none`;

    case EXrayMaterialDeclaration.EMPTY_NAME:
      return `${source} asks for '${describeBumpMode(declaration.mode)}' with an empty bump name`;

    case EXrayMaterialDeclaration.DECLARED:
      return `${source}, mode '${describeBumpMode(declaration.mode)}'`;

    default:
      return assertExhaustive(declaration);
  }
}

/**
 * Describes one bump input: the texture the material names and the one the renderer uses.
 *
 * @param input - Input as the backend resolved it.
 * @returns Row text.
 */
export function describeBumpInput(input: XrayMaterialBumpInput): string {
  const located: Nullable<XrayAsset> = getLocatedAsset(input.resolution);
  const line: string = `${input.reference} · ${describeResolution(input.resolution)}`;

  return input.resolution.kind === "substituted" && located ? `${line} (${located.logicalPath})` : line;
}

/**
 * Describes the authored virtual height, which the renderer does not read.
 *
 * @param virtualHeight - Height from the bump chunk in metres, or null when it is not finite.
 * @returns Row text.
 */
export function describeVirtualHeight(virtualHeight: Nullable<number>): string {
  return `${formatNumber(virtualHeight, 3)} m · authoring only, not read by the renderer`;
}

/**
 * Describes a material's detail texture: its name, scale and usage.
 *
 * @param detail - Detail texture the descriptor names.
 * @returns Row text.
 */
export function describeDetail(detail: XrayMaterialDetail): string {
  return `${detail.name} · ×${formatNumber(detail.scale, 1)} · ${describeDetailUsage(detail.usage)}`;
}

/**
 * Describes how the viewer's shading of a material differs from the game's.
 *
 * @param material - Material as the backend resolved it.
 * @returns Row text, or null when there is no difference.
 */
export function describeBumpShading(material: XrayMaterialDescriptor): Nullable<string> {
  const gaps: Array<string> = [];

  if (material.bump?.mode === EXrayBumpMode.PARALLAX) {
    gaps.push("parallax is drawn as plain bump");
  }

  if (
    material.detail?.usage === EXrayDetailUsage.BUMP ||
    material.detail?.usage === EXrayDetailUsage.DIFFUSE_AND_BUMP
  ) {
    gaps.push("the detail bump is not drawn");
  }

  return gaps.length ? `In this viewer, ${gaps.join(" and ")}` : null;
}

/**
 * Describes how the engine applies a detail texture.
 *
 * @param usage - Usage from the two detail flags, or null when neither is set.
 * @returns Short label.
 */
function describeDetailUsage(usage: Nullable<XrayDetailUsage>): string {
  switch (usage) {
    case EXrayDetailUsage.DIFFUSE:
      return "diffuse";

    case EXrayDetailUsage.BUMP:
      return "bump";

    case EXrayDetailUsage.DIFFUSE_AND_BUMP:
      return "diffuse and bump";

    case null:
      return "not applied, no usage flag is set";

    default:
      return assertExhaustive(usage);
  }
}
