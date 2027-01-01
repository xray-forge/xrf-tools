import {
  EXraySurfaceDeclaration,
  EXraySurfaceDraw,
  XraySurfaceDeclaration,
  XraySurfaceDescriptor,
  XraySurfaceDraw,
} from "@xrf/ipc/types/xrf-material-xray-import";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { assertExhaustive, Nullable } from "@xrf/types";

import { IMaterialStateDescriptor } from "./material-description";

/**
 * Scale of an alpha reference, so a row reads `200/255`.
 */
export const ALPHA_REFERENCE_SCALE: number = 255;

/**
 * Describes how the renderer draws a surface, or why that is unknown.
 *
 * A surface drawn opaque by its shader and one drawn opaque for lack of a library look identical in the viewport, so
 * the chip tells them apart.
 *
 * @param descriptor - Surface as the backend resolved it.
 * @returns Label and colour of the chip.
 */
export function describeSurfaceOutcome(descriptor: XraySurfaceDescriptor): IMaterialStateDescriptor {
  switch (descriptor.declaration.kind) {
    case EXraySurfaceDeclaration.UNDECLARED:
      return { color: "default", label: "No shader" };

    case EXraySurfaceDeclaration.NO_LIBRARY:
      return { color: "warning", label: "No shader library" };

    case EXraySurfaceDeclaration.UNREADABLE:
      return { color: "error", label: "Library unreadable" };

    case EXraySurfaceDeclaration.UNDEFINED:
      return { color: "warning", label: "Shader undefined" };

    case EXraySurfaceDeclaration.UNMODELLED:
      return { color: "warning", label: "Class not modelled" };

    case EXraySurfaceDeclaration.SCRIPTED:
    case EXraySurfaceDeclaration.DESCRIBED:
      return describeDrawState(descriptor.draw);

    default:
      return assertExhaustive(descriptor.declaration);
  }
}

/**
 * Describes how a surface is composited.
 *
 * @param draw - Pass the backend resolved.
 * @returns Row text, or null for an opaque surface.
 */
export function describeSurfaceDraw(draw: XraySurfaceDraw): Nullable<string> {
  switch (draw.kind) {
    case EXraySurfaceDraw.OPAQUE:
      return null;

    case EXraySurfaceDraw.ALPHA_TESTED:
      return (
        `killed below ${draw.reference}/${ALPHA_REFERENCE_SCALE} · the deferred pixel shader's own constant, ` +
        "not the authored reference"
      );

    case EXraySurfaceDraw.BLENDED:
      return (
        `source alpha over the background, killed below ${draw.reference}/${ALPHA_REFERENCE_SCALE} · ` +
        "depth tested and not written"
      );

    case EXraySurfaceDraw.ADDED:
      return (
        `${draw.isWeighted ? "added to the background by its alpha" : "added whole to the background"}, ` +
        `killed below ${draw.reference}/${ALPHA_REFERENCE_SCALE} · depth tested and not written`
      );

    case EXraySurfaceDraw.MULTIPLIED:
      return draw.isDoubled
        ? "multiplied both ways into the background, doubling it · depth tested and not written"
        : "multiplied into the background · depth tested and not written";

    case EXraySurfaceDraw.INVISIBLE:
      return "the background times one and the surface times zero · submitted, drawn, and contributing nothing";

    case EXraySurfaceDraw.WATER:
      return draw.isSoft
        ? "water, reflecting the sky and blended over the depth behind it · depth tested and not written"
        : "water, reflecting the sky and drawn whole · depth tested and not written";

    default:
      return assertExhaustive(draw);
  }
}

/**
 * Describes a surface's shader declaration, or why there is none.
 *
 * @param declaration - Declaration the backend read.
 * @param library - The `shaders.xr` it was read from, or null when none was located.
 * @returns Row text.
 */
export function describeSurfaceDeclaration(declaration: XraySurfaceDeclaration, library: Nullable<XrayAsset>): string {
  const source: string = library ? library.logicalPath : "shaders.xr";

  switch (declaration.kind) {
    case EXraySurfaceDeclaration.UNDECLARED:
      return "nothing is dressed by this entry, so no shader was looked up for it";

    case EXraySurfaceDeclaration.NO_LIBRARY:
      return "no searched root holds shaders.xr, so nothing is known about this surface";

    case EXraySurfaceDeclaration.UNREADABLE:
      return `${source} could not be read: ${declaration.reason}`;

    case EXraySurfaceDeclaration.UNDEFINED:
      return `${source} defines no shader of this name, so the engine falls back to its default shader`;

    case EXraySurfaceDeclaration.UNMODELLED:
      return `${source}, class '${declaration.class}' · this viewer derives no pass from that class`;

    case EXraySurfaceDeclaration.SCRIPTED:
      return [
        `${declaration.script}, function '${declaration.function}'`,
        // A script replaces the class `shaders.xr` gives the same name.
        "read instead of the blender library, as the engine reads it",
        declaration.isBlended ? "composited" : "written",
        ...(declaration.isAlphaTested ? ["alpha tested"] : []),
        declaration.isDepthWritten ? "depth written" : "depth not written",
        ...(declaration.isWallmark ? ["wall mark"] : []),
      ].join(" · ");

    case EXraySurfaceDeclaration.DESCRIBED:
      return [
        source,
        `class '${declaration.class}'`,
        ...describeAlphaKnobs(declaration.isAlphaUsed, declaration.alphaReference),
        ...(declaration.isStrictSorting ? ["strict sorting"] : []),
      ].join(" · ");

    default:
      return assertExhaustive(declaration);
  }
}

/**
 * Describes how the viewer's drawing of a surface differs from the game's.
 *
 * @param descriptor - Surface as the backend resolved it.
 * @returns Row text, or null when there is no difference.
 */
export function describeSurfaceShading(descriptor: XraySurfaceDescriptor): Nullable<string> {
  if (descriptor.draw.kind !== EXraySurfaceDraw.BLENDED) {
    return null;
  }

  return (
    "In this viewer, blended surfaces are sorted by distance from the camera rather than by the engine's own pass " +
    "order, so two of them crossing may composite in the other order"
  );
}

/**
 * Describes the chip of a surface whose shader was read.
 */
function describeDrawState(draw: XraySurfaceDraw): IMaterialStateDescriptor {
  switch (draw.kind) {
    case EXraySurfaceDraw.OPAQUE:
      return { color: "default", label: "Opaque" };

    case EXraySurfaceDraw.ALPHA_TESTED:
      return { color: "success", label: "Cut out" };

    case EXraySurfaceDraw.BLENDED:
      return { color: "success", label: "Blended" };

    case EXraySurfaceDraw.ADDED:
      return { color: "success", label: "Added" };

    case EXraySurfaceDraw.MULTIPLIED:
      return { color: "success", label: draw.isDoubled ? "Multiplied 2x" : "Multiplied" };

    case EXraySurfaceDraw.INVISIBLE:
      return { color: "default", label: "Draws nothing" };

    case EXraySurfaceDraw.WATER:
      return { color: "success", label: draw.isSoft ? "Soft water" : "Water" };

    default:
      return assertExhaustive(draw);
  }
}

/**
 * Describes the alpha settings a blender class writes, leaving out those it does not.
 */
function describeAlphaKnobs(isAlphaUsed: Nullable<boolean>, reference: Nullable<number>): Array<string> {
  const knobs: Array<string> = [];

  if (isAlphaUsed !== null) {
    knobs.push(isAlphaUsed ? "alpha channel used" : "alpha channel unused");
  }

  if (reference !== null) {
    knobs.push(`alpha ref ${reference}`);
  }

  return knobs;
}
