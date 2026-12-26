import { FolderOpenIcon } from "@xrf/ui/icons/folder-open";
import { InfoIcon } from "@xrf/ui/icons/info";

import { IShellPanel } from "@/core/shell/panels/shell-panel";

import { ArchiveFileDetailsPanel } from "./file-details";
import { ArchivesMenu } from "./tree";

/**
 * Ids of the archives explorer's panels.
 */
export enum EArchivePanelId {
  DETAILS = "details",
  FILES = "archives",
}

/**
 * Panels the archives explorer adds to the shell.
 */
export const ARCHIVE_EXPLORER_PANELS: Array<IShellPanel> = [
  {
    id: EArchivePanelId.FILES,
    label: "Archives",
    icon: <FolderOpenIcon />,
    side: "left",
    isOpenByDefault: true,
    render: () => <ArchivesMenu />,
  },
  {
    id: EArchivePanelId.DETAILS,
    label: "File details",
    icon: <InfoIcon />,
    isOpenByDefault: false,
    render: () => <ArchiveFileDetailsPanel />,
  },
];
