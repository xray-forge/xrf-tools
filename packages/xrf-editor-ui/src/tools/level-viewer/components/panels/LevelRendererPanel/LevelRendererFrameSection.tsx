import { ABSENT_VALUE, formatCount, formatMilliseconds } from "@xrf/format";
import { RenderDeviceReport, RenderFrameReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { describeRenderBackend } from "@/core/render/lib/settings/device/render-backend-choice";

interface ILevelRendererFrameSectionProps extends BaseComponentProps {
  frame: RenderFrameReport;
  /** The GPU the renderer draws on; null while it holds none. */
  device: Nullable<RenderDeviceReport>;
}

/**
 * What a frame costs: its time and its worst, the render thread's own share, what it drew, and on what.
 */
export function LevelRendererFrameSection({
  "data-testid": dataTestId = "level-renderer-frame-section",
  id,
  className,
  frame,
  device,
}: ILevelRendererFrameSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Frame"}>
      <EditorPanelProperty label={"Frame time"} value={formatMilliseconds(frame.frameTime ?? 0)} />
      <EditorPanelProperty label={"Worst frame"} value={formatMilliseconds(frame.frameTimeMax ?? 0)} />
      <EditorPanelProperty label={"Render thread"} value={formatMilliseconds(frame.cpuTime ?? 0)} />
      <EditorPanelProperty label={"Frames a second"} value={formatCount(Math.round(frame.framesPerSecond ?? 0))} />
      <EditorPanelProperty label={"Taking a sector in"} value={formatMilliseconds(frame.sectorTime ?? 0)} />
      <EditorPanelProperty
        label={"Graphics API"}
        value={device ? describeRenderBackend(device.backend) : ABSENT_VALUE}
      />
      <EditorPanelProperty label={"GPU"} value={device?.adapter ?? ABSENT_VALUE} />
    </EditorPanelSection>
  );
}
