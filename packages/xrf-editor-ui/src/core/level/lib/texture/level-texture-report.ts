import {
  ERenderTextureGroup,
  ERenderTextureState,
  RenderTextureGroup,
  RenderTextureReport,
  RenderTextureState,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { ETextureResidency, ILevelSurfaceTexture } from "@/core/level/lib/surface/level-surface-texture";

/**
 * Texture reference with a problem.
 */
export interface ILevelTextureFinding {
  reference: string;
  reason: string;
  /** Whether surfaces sample the texture, or only grass. */
  group: RenderTextureGroup;
}

/**
 * State of a level's textures.
 */
export interface ILevelTextureReport {
  /** Number of uploaded references, including fallbacks. */
  uploaded: number;
  /** Number of references left unread until a mode that uses them draws. */
  notResident: number;
  /** References with problems, in the order they were read. */
  findings: ReadonlyArray<ILevelTextureFinding>;
  /** State of each requested reference, keyed by reference without its image extension. */
  residency: ReadonlyMap<string, ILevelSurfaceTexture>;
}

/**
 * Report of a closed level or of one with no texture read yet.
 */
export const EMPTY_LEVEL_TEXTURE_REPORT: ILevelTextureReport = {
  notResident: 0,
  residency: new Map(),
  findings: [],
  uploaded: 0,
};

/**
 * Returns the state of each texture of an entry.
 *
 * @param references - Texture references of the entry.
 * @param report - Texture report of the level.
 * @returns One state per reference, in the same order; unreported ones are unrequested.
 */
export function listLevelSurfaceTextures(
  references: ReadonlyArray<string>,
  report: ILevelTextureReport = EMPTY_LEVEL_TEXTURE_REPORT
): Array<ILevelSurfaceTexture> {
  return references.map((reference: string) => ({
    reason: null,
    state: ETextureResidency.UNREQUESTED,
    upload: null,
    ...report.residency.get(stripTextureExtension(reference)),
    reference,
  }));
}

/**
 * Converts the renderer's texture states to a level texture report.
 */
export function toLevelTextureReport(described: Array<RenderTextureReport>): ILevelTextureReport {
  const residency: Map<string, ILevelSurfaceTexture> = new Map(
    described.map(({ reference, state }: RenderTextureReport) => [
      stripTextureExtension(reference),
      toLevelSurfaceTexture(reference, state),
    ])
  );
  const groups: Map<string, RenderTextureGroup> = new Map(
    described.map(({ group, reference }: RenderTextureReport) => [reference, group])
  );
  const findings: Array<ILevelTextureFinding> = [];
  let uploaded: number = 0;
  let notResident: number = 0;

  residency.forEach(({ reason, reference, state }: ILevelSurfaceTexture) => {
    if (reason) {
      findings.push({ group: groups.get(reference) ?? ERenderTextureGroup.SURFACES, reason, reference });
    }

    // A fallback counts as uploaded; a loading or non-resident texture does not.
    if (state === ETextureResidency.NOT_RESIDENT) {
      notResident += 1;
    } else if (state !== ETextureResidency.LOADING) {
      uploaded += 1;
    }
  });

  return { notResident, residency, findings, uploaded };
}

/**
 * Returns a texture reference without its image extension, since the renderer holds one texture for both spellings.
 */
function stripTextureExtension(reference: string): string {
  return reference.replace(/\.(tga|dds|bmp|ogm)$/i, "");
}

function toLevelSurfaceTexture(reference: string, state: RenderTextureState): ILevelSurfaceTexture {
  switch (state.kind) {
    case ERenderTextureState.LOADING:
      return { reason: null, reference, state: ETextureResidency.LOADING, upload: null };

    case ERenderTextureState.LOADED: {
      const levels: string = `${state.levels} ${state.levels === 1 ? "level" : "levels"}`;
      const expanded: string = state.isExpanded ? " · expanded" : "";

      return {
        reason: null,
        reference,
        state: ETextureResidency.RESIDENT,
        upload: `${state.width}×${state.height} · ${state.layout} · ${levels}${expanded}`,
      };
    }

    case ERenderTextureState.NOT_RESIDENT:
      return { reason: null, reference, state: ETextureResidency.NOT_RESIDENT, upload: null };

    case ERenderTextureState.MISSING:
      return {
        reason: "Nothing in the mounted roots answers to it",
        reference,
        state: ETextureResidency.FALLBACK,
        upload: null,
      };

    default:
      return { reason: state.reason, reference, state: ETextureResidency.FALLBACK, upload: null };
  }
}
