import { flowResult } from "@wirestate/mobx";
import { useInjection } from "@wirestate/react";
import { formatBytes, formatCount } from "@xrf/format";
import { ArchiveSubject } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { DialogHeader } from "@xrf/ui/dialog/header";
import { Dialog, DialogActions, DialogContent } from "@xrf/ui/dialog/modal";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { UnarchiveIcon } from "@xrf/ui/icons/unarchive";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback, useId } from "react";

import { getSubjectRoot, getSubjectSize } from "@/core/archive/lib/subject";
import { ReplaceConfirmDialog } from "@/core/jobs/components/ReplaceConfirmDialog";
import { IReplaceRetry, IReplaceRetryStart, useReplaceRetry } from "@/core/jobs/lib/use-replace-retry";
import { EToolId } from "@/core/routing/tool";
import { resolveOutputPath } from "@/core/settings/lib/output-path";
import { IPathField, PathFormRow, usePathField } from "@/core/ui/form";
import { ArchivesService } from "@/tools/archives-explorer/services/archives";

interface IArchiveUnpackDialogProps extends BaseComponentProps {
  isOpen: boolean;
  onClose: () => void;
}

/**
 * Dialog that asks for a destination, starts unpacking every file of the open subject and closes. It asks again before
 * replacing existing files.
 */
export function ArchiveUnpackDialog({
  "data-testid": dataTestId = "archive-unpack-dialog",
  id,
  className,
  isOpen,
  onClose,
}: IArchiveUnpackDialogProps): ReactElement {
  const archivesService: ArchivesService = useInjection(ArchivesService);
  const titleId: string = useId();

  const subject: Nullable<ArchiveSubject> = archivesService.subject.value;
  const isWriting: boolean = archivesService.isWriting;

  const destination: IPathField = usePathField({
    tool: EToolId.ARCHIVES_EXPLORER,
    id: "unpack-destination",
    title: "Select output directory",
    isDirectory: true,
    isSave: true,
    isDisabled: isWriting,
    seed: () => resolveOutputPath(EToolId.ARCHIVES_EXPLORER),
  });

  // The question about replacing files comes after this dialog closes.
  const extract: IReplaceRetry<string> = useReplaceRetry(
    useCallback(
      ({ request: path, isForced }: IReplaceRetryStart<string>) =>
        flowResult(archivesService.extractDirectory({ prefix: "", destination: path, isForced })),
      [archivesService]
    )
  );

  const onUnpack = useCallback(async (): Promise<void> => {
    if (!destination.value) {
      return;
    }

    // No form encloses the field to record its use.
    destination.commit();
    onClose();

    // The extraction and its notice report the outcome.
    await extract.run(destination.value);
  }, [destination, extract, onClose]);

  return (
    <>
      <ReplaceConfirmDialog retry={extract} />

      <Dialog
        data-testid={dataTestId}
        id={id}
        className={className}
        aria-labelledby={titleId}
        fullWidth
        maxWidth={"sm"}
        open={isOpen}
        onClose={onClose}
      >
        <DialogHeader
          title={"Unpack"}
          titleId={titleId}
          icon={<UnarchiveIcon fontSize={"small"} />}
          closeLabel={"Close unpack"}
          onClose={onClose}
        />

        <DialogContent className={"flex flex-col gap-4"}>
          <div>
            <Typography className={"font-monospace wrap-anywhere"} variant={"body2"}>
              {getSubjectRoot(subject)}
            </Typography>

            <Typography className={"text-text-secondary"} variant={"caption"}>
              {formatCount(archivesService.entries.length)} files · {formatBytes(getSubjectSize(subject))}
            </Typography>
          </div>

          <PathFormRow
            isDisabled={isWriting}
            label={"Output"}
            description={"Directory the whole tree is unpacked into, with its folder layout"}
            field={destination}
          />
        </DialogContent>

        <DialogActions>
          <Button size={"small"} onClick={onClose}>
            Cancel
          </Button>

          <Button
            size={"small"}
            variant={"contained"}
            disabled={isWriting || !destination.isValid || !archivesService.entries.length}
            startIcon={<UnarchiveIcon fontSize={"small"} />}
            onClick={() => void onUnpack()}
          >
            Unpack
          </Button>
        </DialogActions>
      </Dialog>
    </>
  );
}
