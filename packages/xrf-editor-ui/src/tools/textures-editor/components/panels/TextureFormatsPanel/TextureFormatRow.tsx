import { formatBytes } from "@xrf/format";
import { TextureEncodingReport } from "@xrf/ipc/types/xrf-editor-textures";
import { Chip } from "@xrf/ui/badge";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ListItemButton } from "@xrf/ui/list";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

interface ITextureFormatRowProps extends BaseComponentProps {
  candidate: TextureEncodingReport;
  isChosen: boolean;
  onChoose: () => void;
}

/**
 * One candidate format: what it would cost, what it would lose, and which renderers load it. One the document did not
 * keep, past the bytes it holds, is shown and cannot be chosen.
 */
export function TextureFormatRow({
  "data-testid": dataTestId = "texture-format-row",
  id,
  className,
  candidate,
  isChosen,
  onChoose,
}: ITextureFormatRowProps): ReactElement {
  return (
    <ListItemButton
      data-testid={dataTestId}
      id={id}
      className={cn("flex-col items-stretch gap-2 rounded-surface py-2", className)}
      selected={isChosen}
      disabled={!candidate.isKept}
      onClick={onChoose}
    >
      <div className={"flex w-full items-center justify-between gap-2"}>
        <Typography variant={"body2"}>{candidate.label}</Typography>

        <Chip
          size={"small"}
          variant={"outlined"}
          color={candidate.supportSummary.startsWith("all renderers") ? "default" : "warning"}
          label={candidate.supportSummary}
        />
      </div>

      <div>
        <EditorPanelProperty label={"On disk"} value={formatBytes(candidate.fileBytes)} />
        <EditorPanelProperty label={"Uploaded"} value={formatBytes(candidate.gpuBytes)} />
        <EditorPanelProperty
          label={"Quality"}
          value={candidate.psnr === null ? "lossless" : `${candidate.psnr.toFixed(1)} dB additional`}
        />
        <EditorPanelProperty label={"Encoding time"} value={`${candidate.encodeDuration} ms`} />
      </div>

      {candidate.isKept ? null : (
        <Typography variant={"caption"} color={"text.secondary"}>
          Too large to keep beside the texture as read, so it cannot be chosen.
        </Typography>
      )}
    </ListItemButton>
  );
}
