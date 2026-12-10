import {
  ERenderTextureGroup,
  ERenderTextureState,
  RenderTextureGroup,
  RenderTextureReport,
  RenderTextureState,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { ETextureResidency, ILevelSurfaceTexture } from "@/core/level/lib/surface/level-surface-texture";

/** One reference the textures have something to say about, for a viewer reporting what a level is missing. */
export interface ILevelTextureFinding {
  reference: string;
  reason: string;
  /** What of the level samples it: its surfaces, or its grass alone. */
  group: RenderTextureGroup;
}

/**
 * What a level's textures came to, as data.
 */
export interface ILevelTextureReport {
  /** References uploaded, which is what a viewer counts. */
  uploaded: number;
  /** References held unread on purpose until a mode that reads them draws, which are neither uploaded nor problems. */
  notResident: number;
  /** Every reference that could not be answered for properly, in the order they were read. */
  findings: ReadonlyArray<ILevelTextureFinding>;
  /** What became of each reference that has been asked for, keyed by it. */
  residency: ReadonlyMap<string, ILevelSurfaceTexture>;
}

/** Nothing read yet, which is also what a closed level reports. */
export const EMPTY_LEVEL_TEXTURE_REPORT: ILevelTextureReport = {
  notResident: 0,
  residency: new Map(),
  findings: [],
  uploaded: 0,
};

/**
 * What became of each texture an entry dresses with.
 *
 * @param references - The textures the entry names, in the order it names them.
 * @param report - What the level's textures came to.
 * @returns One answer per reference, in the same order.
 */
export function listLevelSurfaceTextures(
  references: ReadonlyArray<string>,
  report: ILevelTextureReport = EMPTY_LEVEL_TEXTURE_REPORT
): Array<ILevelSurfaceTexture> {
  return references.map(
    (reference: string) =>
      report.residency.get(reference) ?? { reason: null, reference, state: ETextureResidency.UNREQUESTED, upload: null }
  );
}

/**
 * @param described - What a native viewport said became of each texture its level samples.
 * @returns The same, as the level's panels read it.
 */
export function toLevelTextureReport(described: Array<RenderTextureReport>): ILevelTextureReport {
  const residency: Map<string, ILevelSurfaceTexture> = new Map(
    described.map(({ reference, state }: RenderTextureReport) => [reference, toLevelSurfaceTexture(reference, state)])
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

    // A fallback is uploaded as a file is; a load on its way is not yet, and one not resident not at all.
    if (state === ETextureResidency.NOT_RESIDENT) {
      notResident += 1;
    } else if (state !== ETextureResidency.LOADING) {
      uploaded += 1;
    }
  });

  return { notResident, residency, findings, uploaded };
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
