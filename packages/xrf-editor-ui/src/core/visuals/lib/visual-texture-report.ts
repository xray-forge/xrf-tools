import { SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";
import { XrayMaterialBumpInput } from "@xrf/ipc/types/xrf-material-xray-import";
import { ERenderTextureState, RenderTextureReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { toLogicalKey } from "@xrf/path";
import { assertExhaustive, Nullable, Optional } from "@xrf/types";

import { getLocatedAsset } from "@/core/assets/lib/resolution";
import { IVisualBumpStatus } from "@/core/visuals/lib/visual-bump";
import { EVisualTextureState, IVisualTextureStatus, toInitialTextureState } from "@/core/visuals/lib/visual-texture";

/**
 * State of one texture, as the renderer reported it.
 */
interface IVisualTextureOutcome {
  state: EVisualTextureState;
  reason: Nullable<string>;
}

/**
 * State of a texture that the renderer has not reported yet.
 */
const PENDING: IVisualTextureOutcome = { reason: null, state: EVisualTextureState.LOADING };

/**
 * Maps the renderer's reports to texture states, keyed by the logical key of the reference.
 *
 * @param reports - Reports of every texture the scene samples.
 */
function toOutcomes(reports: Array<RenderTextureReport>): Map<string, IVisualTextureOutcome> {
  return new Map(
    reports.map((report: RenderTextureReport): [string, IVisualTextureOutcome] => {
      const { state } = report;

      switch (state.kind) {
        case ERenderTextureState.LOADING:
        case ERenderTextureState.NOT_RESIDENT:
          return [toLogicalKey(report.reference), PENDING];

        case ERenderTextureState.LOADED:
          return [
            toLogicalKey(report.reference),
            { reason: null, state: state.isExpanded ? EVisualTextureState.DECODED : EVisualTextureState.APPLIED },
          ];

        case ERenderTextureState.MISSING:
          return [toLogicalKey(report.reference), { reason: null, state: EVisualTextureState.UNRESOLVED }];

        case ERenderTextureState.FAILED:
          return [toLogicalKey(report.reference), { reason: state.reason, state: EVisualTextureState.FAILED }];

        default:
          return assertExhaustive(state);
      }
    })
  );
}

/**
 * Returns the state of one half of a bump pair, which is loading until the renderer reports it.
 *
 * @param outcomes - Reported states, keyed by the logical key of the reference.
 * @param input - Half of the bump pair.
 */
function toHalfOutcome(
  outcomes: Map<string, IVisualTextureOutcome>,
  input: XrayMaterialBumpInput
): IVisualTextureOutcome {
  return outcomes.get(toLogicalKey(input.reference)) ?? PENDING;
}

/**
 * Returns the status of each submesh's base texture, by submesh index.
 *
 * A located texture takes the state the renderer reports; any other keeps the state of its resolution.
 *
 * @param selected - Open visual.
 * @param reports - Reports of every texture the renderer samples; empty before the first report.
 */
export function toVisualTextureStatuses(
  selected: SelectedVisualDescription,
  reports: Array<RenderTextureReport>
): Map<number, IVisualTextureStatus> {
  const outcomes: Map<string, IVisualTextureOutcome> = toOutcomes(reports);

  return new Map(
    selected.dependencies.textures.map((texture) => {
      const initial: EVisualTextureState = toInitialTextureState(texture.resolution);
      const outcome: IVisualTextureOutcome =
        initial === EVisualTextureState.LOADING
          ? (outcomes.get(toLogicalKey(texture.reference)) ?? PENDING)
          : { reason: null, state: initial };

      return [texture.submeshIndex, { ...outcome, submeshIndex: texture.submeshIndex }];
    })
  );
}

/**
 * Returns the status of each submesh's bump pair, by submesh index.
 *
 * A submesh without a pair, or with a half that is not located, is left out.
 *
 * @param selected - Open visual.
 * @param reports - Reports of every texture the renderer samples; empty before the first report.
 */
export function toVisualBumpStatuses(
  selected: SelectedVisualDescription,
  reports: Array<RenderTextureReport>
): Map<number, IVisualBumpStatus> {
  const outcomes: Map<string, IVisualTextureOutcome> = toOutcomes(reports);

  return new Map(
    selected.dependencies.textures.flatMap((texture): Array<[number, IVisualBumpStatus]> => {
      const pair = selected.materials[texture.reference]?.bump;

      if (!pair || !getLocatedAsset(pair.bump.resolution) || !getLocatedAsset(pair.companion.resolution)) {
        return [];
      }

      const bump: IVisualTextureOutcome = toHalfOutcome(outcomes, pair.bump);
      const companion: IVisualTextureOutcome = toHalfOutcome(outcomes, pair.companion);
      const reason: Optional<Nullable<string>> = bump.reason ?? companion.reason;

      return [
        [
          texture.submeshIndex,
          { bump: bump.state, companion: companion.state, reason: reason ?? null, submeshIndex: texture.submeshIndex },
        ],
      ];
    })
  );
}
