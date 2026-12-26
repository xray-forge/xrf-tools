import { flowResult } from "@wirestate/mobx";
import { useInjection } from "@wirestate/react";
import { formatBytes, formatCount } from "@xrf/format";
import { ArchiveExtractDirectoryResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { FolderOpenIcon } from "@xrf/ui/icons/folder-open";
import { SaveAltIcon } from "@xrf/ui/icons/save-alt";
import { UnarchiveIcon } from "@xrf/ui/icons/unarchive";
import { CenteredColumn } from "@xrf/ui/layout/centered-column";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback, useMemo } from "react";

import { IArchiveEntry } from "@/core/archive/lib/entry";
import { isUnderArchiveDirectory } from "@/core/archive/lib/tree";
import { ReplaceConfirmDialog } from "@/core/jobs/components/ReplaceConfirmDialog";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { IReplaceRetry, IReplaceRetryStart, useReplaceRetry } from "@/core/jobs/lib/use-replace-retry";
import { askToOpenDirectory } from "@/core/path/native-dialog";
import { resolveDirectoryDestination } from "@/tools/archives-explorer/lib/resolve-directory-destination";
import { ArchivesService } from "@/tools/archives-explorer/services/archives";

interface IArchiveDirectoryContentProps extends BaseComponentProps {
  path: string;
  /** Opens the unpack dialog, which the tree root offers instead of a directory extraction. */
  onUnpack: () => void;
}

/**
 * Content area of a selected directory: the number and size of the files below it, and the action that extracts them.
 */
export function ArchiveDirectoryContent({
  "data-testid": dataTestId = "archive-directory-content",
  id,
  className,
  path,
  onUnpack,
}: IArchiveDirectoryContentProps): ReactElement {
  const archivesService: ArchivesService = useInjection(ArchivesService);

  const files: Array<IArchiveEntry> = archivesService.entries;
  const extraction: JobOperation<ArchiveExtractDirectoryResult> = archivesService.extraction;
  const isWriting: boolean = archivesService.isWriting;
  const extracted: Nullable<ArchiveExtractDirectoryResult> = extraction.result;
  const isStopped: boolean = extracted?.outcome === EJobOutcome.CANCELLED;

  const summary = useMemo(() => {
    let count: number = 0;
    let size: number = 0;

    // The backend extracts by the same rule, so the count matches what it writes.
    for (const entry of files) {
      if (isUnderArchiveDirectory(entry, path)) {
        count += 1;
        size += entry.sizeReal;
      }
    }

    return { count, size };
  }, [files, path]);

  const extract: IReplaceRetry<string> = useReplaceRetry(
    useCallback(
      ({ request: destination, isForced }: IReplaceRetryStart<string>) =>
        flowResult(archivesService.extractDirectory({ prefix: path, destination, isForced })),
      [archivesService, path]
    )
  );

  const onExtract = useCallback(async () => {
    const picked: Nullable<string> = await askToOpenDirectory({ title: `Extract ${path} into` });

    if (picked) {
      // The alerts below show the outcome.
      await extract.run(await resolveDirectoryDestination(picked, path));
    }
  }, [extract, path]);

  return (
    <CenteredColumn data-testid={dataTestId} id={id} className={cn("gap-2 p-6", className)}>
      <ReplaceConfirmDialog retry={extract} />

      <FolderOpenIcon className={"text-text-secondary"} />

      <Typography className={"font-monospace wrap-anywhere"} variant={"subtitle1"}>
        {path || "Tree root"}
      </Typography>

      <Typography className={"text-text-secondary"} variant={"body2"}>
        {formatCount(summary.count)} files · {formatBytes(summary.size)}
      </Typography>

      {path ? (
        <Button
          variant={"contained"}
          size={"small"}
          disabled={isWriting || !summary.count}
          startIcon={<SaveAltIcon fontSize={"small"} />}
          onClick={onExtract}
        >
          {extraction.isRunning ? "Extracting..." : "Extract directory"}
        </Button>
      ) : (
        <Button
          aria-haspopup={"dialog"}
          variant={"contained"}
          size={"small"}
          disabled={isWriting || !summary.count}
          startIcon={<UnarchiveIcon fontSize={"small"} />}
          onClick={onUnpack}
        >
          Unpack...
        </Button>
      )}

      {extraction.error ? (
        <div className={"mt-4 max-w-120"}>
          <Alert severity={"error"} variant={"outlined"} onClose={extraction.reset}>
            <Typography className={"wrap-break-word"} variant={"caption"}>
              {extraction.error}
            </Typography>
          </Alert>
        </div>
      ) : null}

      {extracted ? (
        <div className={"mt-4 max-w-120"}>
          <Alert severity={isStopped ? "info" : "success"} variant={"outlined"} onClose={extraction.reset}>
            <Typography className={"wrap-break-word"} variant={"caption"}>
              {isStopped
                ? `Stopped after ${formatCount(extracted.extractedCount)} files. What was written was left in ${extracted.destination}`
                : `Extracted ${formatCount(extracted.extractedCount)} files to ${extracted.destination}`}
            </Typography>
          </Alert>
        </div>
      ) : null}
    </CenteredColumn>
  );
}
