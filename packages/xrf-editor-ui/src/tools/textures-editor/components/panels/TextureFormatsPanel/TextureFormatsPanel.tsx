import { useInjection } from "@wirestate/react";
import { formatBytes } from "@xrf/format";
import {
  TextureDescription,
  TextureEncodingComparison,
  TextureEncodingReport,
} from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { EditorPanelEmpty, EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverNote } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { Stack } from "@xrf/ui/layout/stack";
import { List } from "@xrf/ui/list";
import { ReactElement, useCallback } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";
import { TextureEncodingService } from "@/tools/textures-editor/services/texture-encoding";

import { TextureFormatRow } from "./TextureFormatRow";

/**
 * Panel that compares the texture in every candidate format and chooses the one a save writes.
 */
export function TextureFormatsPanel({
  "data-testid": dataTestId = "texture-formats-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);
  const documentService: TextureDocumentService = useInjection(TextureDocumentService);
  const encodingService: TextureEncodingService = useInjection(TextureEncodingService);

  const description: Nullable<TextureDescription> = selectionService.selected.value;
  const comparison: Nullable<TextureEncodingComparison> = encodingService.comparison;

  const onCompare = useCallback(() => void encodingService.run("kaiser"), [encodingService]);

  if (!description) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Formats"}>
        <EditorPanelEmpty label={"No texture selected. What each format would cost it shows here."} />
      </EditorPanel>
    );
  }

  return (
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Formats"}>
      <EditorPanelSection title={"As read"} caption={"The pixels every format is weighed from"}>
        <EditorPanelProperty
          label={"Format"}
          value={comparison?.current.label ?? description.base?.shape?.format ?? "-"}
        />
        <EditorPanelProperty
          label={"On disk"}
          value={comparison ? formatBytes(comparison.current.fileBytes) : formatBytes(description.base?.size ?? 0)}
        />
        {comparison ? (
          <EditorPanelProperty label={"Uploaded"} value={formatBytes(comparison.current.gpuBytes)} />
        ) : null}
      </EditorPanelSection>

      <EditorPanelSection
        title={"Candidates"}
        caption={"Every figure is what a re-encode adds on top of the file as it stands"}
      >
        <Stack className={"mb-2"} direction={"row"} spacing={1}>
          <Button
            data-testid={"texture-formats-compare"}
            size={"small"}
            variant={"contained"}
            disabled={encodingService.compare.isRunning || !documentService.held.isReady}
            onClick={onCompare}
          >
            {comparison ? "Weigh again" : "Weigh formats"}
          </Button>

          {encodingService.compare.isRunning ? (
            <Button data-testid={"texture-formats-cancel"} size={"small"} onClick={encodingService.compare.cancel}>
              Stop
            </Button>
          ) : null}
        </Stack>

        {encodingService.compare.error ? <Alert severity={"error"}>{encodingService.compare.error}</Alert> : null}

        {comparison ? (
          <List dense disablePadding data-testid={"texture-formats-list"}>
            {comparison.candidates.map((candidate: TextureEncodingReport) => (
              <TextureFormatRow
                key={candidate.format}
                data-testid={`texture-format-${candidate.format}`}
                candidate={candidate}
                isChosen={encodingService.chosen === candidate.format}
                onChoose={() => void encodingService.choose(candidate.format)}
              />
            ))}
          </List>
        ) : (
          <EditorPopoverNote>
            {encodingService.compare.isRunning
              ? "Encoding each candidate from the same reduced levels, cheapest first."
              : "Nothing weighed yet. BC7 alone takes over a second on a large texture, so this is asked for."}
          </EditorPopoverNote>
        )}

        {comparison?.outcome === EJobOutcome.CANCELLED ? (
          <EditorPopoverNote className={"mt-2"}>
            Stopped before every format was weighed. The ones listed are real measurements and can still be saved.
          </EditorPopoverNote>
        ) : null}

        {comparison && !comparison.isKept ? (
          <EditorPopoverNote className={"mt-2"}>
            These pixels are too large for the editor to keep, so a save that re-encodes them cannot be undone and saved
            back to them.
          </EditorPopoverNote>
        ) : null}
      </EditorPanelSection>

      {documentService.texture.isEdited("content") ? (
        <EditorPanelSection title={"Pending"}>
          <EditorPopoverNote>
            {encodingService.chosenReport
              ? `Saving writes this texture as ${encodingService.chosenReport.label}. The descriptor's own format is ` +
                "updated with it, except for BC7, which ETFormat cannot name."
              : "Saving writes this texture back as it was read, and the descriptor's format with it."}
          </EditorPopoverNote>
        </EditorPanelSection>
      ) : null}
    </EditorPanel>
  );
}
