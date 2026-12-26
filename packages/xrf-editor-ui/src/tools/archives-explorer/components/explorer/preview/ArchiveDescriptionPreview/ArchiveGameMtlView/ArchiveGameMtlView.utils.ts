import { formatNumber } from "@xrf/format";
import { ArchiveGameMtlMaterial } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";

/**
 * Describes the values of a material that physics uses.
 *
 * @param material - Material to describe.
 * @returns Friction and bounce.
 */
export function describePhysics(material: ArchiveGameMtlMaterial): string {
  const friction: string = formatNumber(material.friction, 2);
  const bouncing: string = formatNumber(material.bouncing, 2);

  return `friction ${friction} · bounce ${bouncing}`;
}

/**
 * Describes how a material passes bullets and sound.
 *
 * @param material - Material to describe.
 * @returns Shoot factor and sound occlusion factor.
 */
export function describeFactors(material: ArchiveGameMtlMaterial): string {
  const shoot: string = formatNumber(material.shootFactor, 2);
  const occlusion: string = formatNumber(material.soundOcclusionFactor, 2);

  return `shoot ${shoot} · sound ${occlusion}`;
}

/**
 * Describes the rest of a material: its text, its flags and the health it costs to stand in.
 *
 * @param material - Material to describe.
 * @returns Phrases in reading order, or null when the material declares none of them.
 */
export function describeMaterial(material: ArchiveGameMtlMaterial): Nullable<string> {
  const parts: Array<string> = [];

  if (material.description) {
    parts.push(material.description);
  }

  if (material.flags.length) {
    parts.push(material.flags.join(", "));
  }

  if (material.injuriousSpeed) {
    parts.push(`costs ${formatNumber(material.injuriousSpeed, 2)} health a second to stand in`);
  }

  return parts.length ? parts.join(" · ") : null;
}
