import { Container } from "@wirestate/core";

import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { VISUAL_INSPECTION } from "@/core/visuals/components/panels/visual-inspection";
import { VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualRenderService } from "@/core/visuals/services/visual-render";
import { VisualViewService } from "@/core/visuals/services/visual-view";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { VisualSequenceService } from "@/tools/xray-visuals-sequencer/services/visual-sequence";
import { VisualsSequencerService } from "@/tools/xray-visuals-sequencer/services/visuals-sequencer";

export { XrayVisualsSequencerTool as Component } from "./XrayVisualsSequencerTool";

export const container: IContainerDefinition = {
  bindings: [
    VisualLoadService,
    VisualSequenceService,
    VisualsSequencerService,
    VisualViewService,
    NativeViewportService,
    VisualRenderService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (container: Container) => [container.get(VisualRenderService)] },
    // The shared inspection panels show the sequencer's visual.
    { token: VISUAL_INSPECTION, factory: (container: Container) => container.get(VisualsSequencerService) },
    // The viewport draws the same visual, posed by the track.
    { token: VISUAL_RENDER_SOURCE, factory: (container: Container) => container.get(VisualsSequencerService) },
  ],
};
