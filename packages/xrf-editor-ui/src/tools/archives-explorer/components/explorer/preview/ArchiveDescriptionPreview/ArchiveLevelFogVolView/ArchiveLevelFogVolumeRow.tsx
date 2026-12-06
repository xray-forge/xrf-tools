import { formatCount } from "@xrf/format";
import { ArchiveDescribeScope, ArchiveLevelFogVolume } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { describeReferenceStatus } from "../ArchiveDescriptionPreview.utils";
import { ArchiveDescriptionReferenceLink } from "../ArchiveDescriptionReferenceLink";

interface IArchiveLevelFogVolumeRowProps extends BaseComponentProps {
  volume: ArchiveLevelFogVolume;
  /** Position in the file, which is the only name a body has. */
  index: number;
  scope: ArchiveDescribeScope;
}

/**
 * One fog body: the config its simulation is read from, and how much geometry that simulation flows around.
 */
export function ArchiveLevelFogVolumeRow({
  "data-testid": dataTestId = "archive-level-fog-volume-row",
  id,
  className,
  volume,
  index,
  scope,
}: IArchiveLevelFogVolumeRowProps): ReactElement {
  const status: Nullable<string> = volume.profile ? describeReferenceStatus(volume.profile, scope) : null;
  const obstacles: string = `${formatCount(volume.obstacles)} ${volume.obstacles === 1 ? "obstacle" : "obstacles"}`;

  return (
    <EditorPanelProperty
      isInline
      data-testid={dataTestId}
      id={id}
      className={className}
      label={`Body ${index + 1}`}
      isMonospace
      value={volume.profile ? <ArchiveDescriptionReferenceLink reference={volume.profile} /> : "Names no profile"}
      caption={status ? `${obstacles} · ${status}` : obstacles}
    />
  );
}
