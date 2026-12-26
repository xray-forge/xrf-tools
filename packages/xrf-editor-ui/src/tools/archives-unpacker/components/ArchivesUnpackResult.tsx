import { formatBytes, formatCount, formatDuration } from "@xrf/format";
import { ArchiveUnpackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";
import { CommandResult, CommandResultPathList, ICommandResultStat } from "@xrf/ui/command-result";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useMemo } from "react";

import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";

interface IArchivesUnpackResultProps extends BaseComponentProps {
  result: ArchiveUnpackResult;
  /** Output directory of the run. The `destination` of the result is display text, not a path to open. */
  outputPath: Nullable<string>;
}

export function ArchivesUnpackResult({
  "data-testid": dataTestId = "archives-unpack-result",
  id,
  className,
  result,
  outputPath,
}: IArchivesUnpackResultProps): ReactElement {
  const stats: Array<ICommandResultStat> = useMemo(
    () => [
      { label: "archives", value: result.archives.length },
      { label: "unpacked", value: formatBytes(result.unpackedSize) },
      { label: "prepare", value: formatDuration(result.prepareDuration) },
      { label: "unpack", value: formatDuration(result.unpackDuration) },
      { label: "elapsed", value: formatDuration(result.duration) },
    ],
    [result]
  );

  const isStopped: boolean = result.outcome === EJobOutcome.CANCELLED;

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={
        isStopped
          ? `Stopped after ${formatCount(result.filesUnpacked)} of ${formatCount(result.filesTotal)} entries. What was written was left in ${result.destination}`
          : `Unpacked ${result.archives.length} archive(s) to ${result.destination}`
      }
      tone={"success"}
      isStopped={isStopped}
      stats={stats}
      actions={<RevealPathButton tool={EToolId.ARCHIVES_UNPACKER} path={outputPath} label={"Show output"} />}
    >
      <CommandResultPathList
        paths={result.archives}
        column={"Archive"}
        emptyLabel={"No archives were unpacked."}
        searchPlaceholder={"Filter by archive"}
      />
    </CommandResult>
  );
}
