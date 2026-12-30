import { AnimationIcon } from "@xrf/ui/icons/animation";
import { PlaylistPlayIcon } from "@xrf/ui/icons/playlist-play";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { VISUAL_PANELS } from "@/core/visuals/components/panels/visual-panels";
import { SequenceMotionsPanel } from "@/tools/xray-visuals-sequencer/components/panels/SequenceMotionsPanel";
import { SequenceTrackPanel } from "@/tools/xray-visuals-sequencer/components/panels/SequenceTrackPanel";

/**
 * Panels of the sequencer. The motions and the track are open by default.
 */
export const SEQUENCER_PANELS: Array<IShellPanel> = [
  {
    icon: <AnimationIcon />,
    id: "motions",
    isOpenByDefault: true,
    label: "Motions",
    render: () => <SequenceMotionsPanel />,
    side: "left",
  },
  {
    icon: <PlaylistPlayIcon />,
    id: "track",
    isOpenByDefault: true,
    label: "Sequence",
    render: () => <SequenceTrackPanel />,
  },
  ...VISUAL_PANELS,
];
