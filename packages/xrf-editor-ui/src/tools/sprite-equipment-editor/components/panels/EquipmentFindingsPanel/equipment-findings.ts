import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { EXrayAssetContainer } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { IEquipmentLayout } from "@/core/sprite-equipment/lib";

/**
 * Kind of a problem in the open sheet.
 */
export enum EEquipmentFindingRule {
  /** Config that could not be read, so no slot is known. */
  CONFIG = "config",
  /** Rectangles that reach outside the sheet. */
  OUTSIDE = "outside",
  /** Sheet read from an archive, which cannot be overwritten in place. */
  ARCHIVED = "archived",
}

/**
 * Lists the problems of the open sheet, worst first.
 *
 * @param metadata - Metadata of the open sheet, or null while nothing is open.
 * @param layout - Lattice of the sheet and its sprites, or null while nothing is open.
 * @returns The findings; none while nothing is open.
 */
export function toEquipmentFindings(
  metadata: Nullable<EquipmentSpriteMetadata>,
  layout: Nullable<IEquipmentLayout>
): Array<IEditorFinding> {
  if (!metadata) {
    return [];
  }

  const findings: Array<IEditorFinding> = [];

  if (metadata.configError) {
    findings.push({
      rule: EEquipmentFindingRule.CONFIG,
      subject: metadata.open.config?.kind === EAssetSource.FILE ? metadata.open.config.path : null,
      message: metadata.configError,
    });
  }

  const outside: ReadonlyArray<EquipmentSprite> = layout?.outside ?? [];

  if (outside.length && layout) {
    findings.push({
      rule: EEquipmentFindingRule.OUTSIDE,
      subject: `${outside.length} of ${layout.sprites.length}`,
      message:
        `The sheet covers ${layout.grid.sheetColumns} by ${layout.grid.sheetRows} cells and these reach past it: ` +
        outside.map((sprite: EquipmentSprite) => sprite.section).join(", "),
    });
  }

  if (!metadata.location.path) {
    findings.push({
      rule: EEquipmentFindingRule.ARCHIVED,
      subject:
        metadata.location.asset?.container.kind === EXrayAssetContainer.ARCHIVE
          ? metadata.location.asset.container.path
          : null,
      message: metadata.location.writeTarget
        ? `The sheet is served out of an archive. A save would create ${metadata.location.writeTarget}, which shadows it.`
        : "The sheet is served out of an archive and no mounted root can take a write, so nothing here can be saved.",
    });
  }

  return findings;
}
