import { formatCount, formatPercent } from "@xrf/format";
import { RenderLightsReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

interface ILevelRendererLightsSectionProps extends BaseComponentProps {
  lights: RenderLightsReport;
}

/**
 * Local lights in view, with shadows and over the frame's limits, and the shadow atlas in use.
 */
export function LevelRendererLightsSection({
  "data-testid": dataTestId = "level-renderer-lights-section",
  id,
  className,
  lights,
}: ILevelRendererLightsSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Lights"}>
      <EditorPanelProperty label={"In view"} value={formatCount(lights.inView)} />
      <EditorPanelProperty label={"Shadowed"} value={formatCount(lights.shadowed)} />
      <EditorPanelProperty
        label={"Past the most a frame holds"}
        value={lights.excess ? `${formatCount(lights.excess)}, the farthest` : "none"}
      />
      <EditorPanelProperty
        label={"Shadow atlas"}
        value={`${formatPercent(lights.atlas.used / Math.max(lights.atlas.capacity, 1))} held`}
      />
      <EditorPanelProperty
        label={"Full clusters"}
        value={
          lights.fullClusters ? `${formatCount(lights.fullClusters)} · ${formatCount(lights.dropped)} left out` : "none"
        }
      />
    </EditorPanelSection>
  );
}
