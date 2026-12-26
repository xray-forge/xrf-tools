import { PlaylistPlayIcon } from "@xrf/ui/icons/playlist-play";

import { JobsPanel } from "@/core/shell/panels/jobs/JobsPanel";
import { IShellPanel } from "@/core/shell/panels/shell-panel";

/**
 * Descriptor of the jobs panel, which the shell publishes only in dev mode.
 */
export const JOBS_PANEL: IShellPanel = {
  icon: <PlaylistPlayIcon />,
  id: "jobs",
  isOpenByDefault: false,
  label: "Jobs",
  render: () => <JobsPanel />,
  side: "right",
};
