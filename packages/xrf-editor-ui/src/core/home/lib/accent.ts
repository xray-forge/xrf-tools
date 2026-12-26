import { IToolGroupAccent } from "@/core/routing/tool";

/**
 * Combines a group's light and dark accents into one colour value that follows the document's colour scheme.
 */
export function toAccentColor(accent: IToolGroupAccent): string {
  return `light-dark(${accent.light}, ${accent.dark})`;
}
