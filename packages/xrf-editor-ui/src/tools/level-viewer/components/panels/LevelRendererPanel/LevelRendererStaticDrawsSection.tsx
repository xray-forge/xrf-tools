import { formatCount } from "@xrf/format";
import { RenderPoolUse, RenderStaticReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

/**
 * Formats the used and total capacity of a static draw pool.
 */
function formatPoolUse({ used, capacity }: RenderPoolUse): string {
  return `${formatCount(used)} of ${formatCount(capacity)}`;
}

interface ILevelRendererStaticDrawsSectionProps extends BaseComponentProps {
  staticDraws: RenderStaticReport;
}

/**
 * Use of the static draw pools, with the clusters and triangles kept by culling and removed by occlusion.
 */
export function LevelRendererStaticDrawsSection({
  "data-testid": dataTestId = "level-renderer-static-draws-section",
  id,
  className,
  staticDraws,
}: ILevelRendererStaticDrawsSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Static draws"}>
      <EditorPanelProperty label={"Slots"} value={formatPoolUse(staticDraws.slots)} />
      <EditorPanelProperty label={"Clusters"} value={formatPoolUse(staticDraws.clusters)} />
      <EditorPanelProperty label={"Places"} value={formatPoolUse(staticDraws.places)} />
      <EditorPanelProperty label={"Instance rows"} value={formatPoolUse(staticDraws.rows)} />
      <EditorPanelProperty label={"Impostors"} value={formatPoolUse(staticDraws.lods)} />
      <EditorPanelProperty label={"Surface list"} value={formatPoolUse(staticDraws.surfaceList)} />
      <EditorPanelProperty label={"Batch draws"} value={formatCount(staticDraws.commands)} />
      <EditorPanelProperty
        label={"Kept"}
        value={`${formatCount(staticDraws.keptClusters)} clusters · ${formatCount(staticDraws.keptTriangles)} triangles`}
      />
      <EditorPanelProperty
        label={"Occluded"}
        value={
          `${formatCount(staticDraws.occludedClusters)} clusters · ` +
          `${formatCount(staticDraws.occludedTriangles)} triangles`
        }
      />
    </EditorPanelSection>
  );
}
