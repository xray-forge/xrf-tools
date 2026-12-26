import { ArchiveAnimationChannel } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { describeChannelDetail, describeChannelKeys } from "./ArchiveAnimationChannelRow.utils";

interface IArchiveAnimationChannelRowProps extends BaseComponentProps {
  channel: ArchiveAnimationChannel;
  /** Label shown instead of the channel's own name. */
  label?: string;
}

/**
 * Row of one animation channel, from any format built on `CEnvelope`, with its keys and value range.
 */
export function ArchiveAnimationChannelRow({
  "data-testid": dataTestId = "archive-animation-channel-row",
  id,
  className,
  channel,
  label,
}: IArchiveAnimationChannelRowProps): ReactElement {
  return (
    <EditorPanelProperty
      isInline
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label ?? channel.name}
      value={describeChannelKeys(channel)}
      caption={describeChannelDetail(channel)}
    />
  );
}
