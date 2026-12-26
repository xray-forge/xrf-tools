import { useInjection } from "@wirestate/react";
import { RenderFrameReport, RenderMemoryReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { EMPTY_LEVEL_RESIDENT } from "@/core/level/lib/render/level-resident";
import { ILevelTextureReport } from "@/core/level/lib/texture/level-texture-report";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { usePolledCommand } from "@/core/operations/lib/use-polled-command";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { RenderMemoryService } from "@/core/render/services/render-memory";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { LevelRendererAppliedSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererAppliedSection";
import { LevelRendererDrawablesSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererDrawablesSection";
import { LevelRendererFrameSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererFrameSection";
import { LevelRendererGraphSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererGraphSection";
import { LevelRendererLightsSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererLightsSection";
import { LevelRendererMemorySection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererMemorySection";
import { LevelRendererParticlesSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererParticlesSection";
import { LevelRendererResidentSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererResidentSection";
import { LevelRendererStaticDrawsSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererStaticDrawsSection";
import { LevelRendererTexturesSection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererTexturesSection";

/**
 * Renderer panel: measured memory, frame costs, applied options and draw counts of the viewport.
 */
export function LevelRendererPanel({
  "data-testid": dataTestId = "level-renderer-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const loadService: LevelLoadService = useInjection(LevelLoadService);
  const drawingService: LevelDrawingService = useInjection(LevelDrawingService);
  const residencyService: LevelResidencyService = useInjection(LevelResidencyService);
  const nativeViewportService: NativeViewportService = useInjection(NativeViewportService);
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);
  const deviceService: RenderDeviceService = useInjection(RenderDeviceService);
  const memoryService: RenderMemoryService = useInjection(RenderMemoryService);

  const frame: RenderFrameReport = nativeViewportService.frame;
  // The polled report adds the reserve and the sections that a frame report lacks, so the frame's totals show first.
  const memory: RenderMemoryReport = usePolledCommand(memoryService.memory) ?? frame.memory;
  const textures: ILevelTextureReport = (residencyService.resident.value ?? EMPTY_LEVEL_RESIDENT).textures;

  if (!loadService.level.value) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Renderer"}>
        <EditorPanelEmpty label={"No level open. Open one to see what it costs to draw."} />
      </EditorPanel>
    );
  }

  return (
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Renderer"}>
      <LevelRendererResidentSection load={nativeViewportService.load} memory={memory} />
      <LevelRendererMemorySection memory={memory} />
      <LevelRendererAppliedSection applied={nativeViewportService.applied} requested={drawingService.options} />

      <LevelRendererFrameSection frame={frame} device={deviceService.device} />
      <LevelRendererGraphSection
        graph={frame.graph}
        settings={renderSettingsService.graph}
        onChange={renderSettingsService.setGraph}
      />
      <LevelRendererStaticDrawsSection staticDraws={frame.staticDraws} />
      <LevelRendererLightsSection lights={frame.lights} />
      <LevelRendererParticlesSection particles={frame.particles} />
      <LevelRendererDrawablesSection drawables={frame.drawables} />

      <LevelRendererTexturesSection textures={textures} />
    </EditorPanel>
  );
}
