import { ArchivePackDirectory } from "@xrf/ipc/types/xrf-archive-pack";
import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Stack } from "@xrf/ui/layout/stack";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

interface IPackerDirectoryChipsProps extends BaseComponentProps {
  directories: Array<ArchivePackDirectory>;
  /** Text after a directory whose rule covers its subdirectories. */
  recursiveSuffix: string;
}

/**
 * Directory rules as chips, each marked when it covers subdirectories.
 */
export function PackerDirectoryChips({
  "data-testid": dataTestId = "packer-directory-chips",
  id,
  className,
  directories,
  recursiveSuffix,
}: IPackerDirectoryChipsProps): ReactElement {
  return (
    <Stack
      data-testid={dataTestId}
      id={id}
      className={cn("flex-wrap gap-1", className)}
      direction={"row"}
      spacing={0.5}
    >
      {directories.map((directory, index) => (
        <Chip
          key={index}
          size={"small"}
          label={`${directory.path || "(root)"}${directory.isRecursive ? recursiveSuffix : ""}`}
          variant={"outlined"}
        />
      ))}
    </Stack>
  );
}
