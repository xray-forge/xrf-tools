import { formatBytesPair, formatCount, formatDuration } from "@xrf/format";
import { ArchivePackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { CommandResult, CommandResultPathList, ICommandResultStat } from "@xrf/ui/command-result";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useMemo } from "react";

import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";

interface IArchivesPackResultProps extends BaseComponentProps {
  result: ArchivePackResult;
}

export function ArchivesPackResult({
  "data-testid": dataTestId = "archives-pack-result",
  id,
  className,
  result,
}: IArchivesPackResultProps): ReactElement {
  const stats: Array<ICommandResultStat> = useMemo(() => {
    // Both sizes share one unit, so they compare at a glance.
    const [sizeSource, sizeWritten] = formatBytesPair(result.sizeSource, result.sizeWritten);

    return [
      { label: "volumes", value: result.volumes.length },
      { label: "packed", value: result.filesTotal },
      { label: "compressed", value: result.filesCompressed },
      { label: "stored", value: result.filesStored },
      // The aliased and skipped counts explain an unexpected size or a missing file.
      { label: "aliased", value: result.filesAliased },
      { label: "skipped", value: result.filesSkipped },
      { label: "source", value: sizeSource },
      { label: "written", value: sizeWritten },
      { label: "elapsed", value: formatDuration(result.duration) },
    ];
  }, [result]);

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={`Packed ${formatCount(result.filesTotal)} file(s) into ${result.volumes.length} volume(s)`}
      tone={"success"}
      stats={stats}
      // Revealing the first volume selects it in the file manager.
      actions={
        <RevealPathButton tool={EToolId.ARCHIVES_PACKER} path={result.volumes[0] ?? null} label={"Show volumes"} />
      }
    >
      <CommandResultPathList
        paths={result.volumes}
        column={"Volume"}
        emptyLabel={"No volumes were written."}
        searchPlaceholder={"Filter by volume"}
      />
    </CommandResult>
  );
}
