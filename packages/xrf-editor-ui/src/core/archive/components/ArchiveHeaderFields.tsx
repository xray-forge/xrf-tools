import { ArchivePackHeader } from "@xrf/ipc/types/xrf-archive-pack";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { FormRow } from "@xrf/ui/form/row";
import { SwitchFormRow } from "@xrf/ui/form/switch-row";
import { TextField } from "@xrf/ui/input";
import { Stack } from "@xrf/ui/layout/stack";
import { ChangeEvent, ReactElement, useId } from "react";

import { ArchiveHeaderEntries } from "@/core/archive/components/ArchiveHeaderEntries";
import {
  DEFAULT_ENTRY_POINT,
  HEADER_AUTO_LOAD,
  HEADER_ENTRY_POINT,
  readHeaderFlag,
  readHeaderValue,
  writeHeaderFlag,
  writeHeaderValue,
} from "@/core/archive/lib/header";

interface IArchiveHeaderFieldsProps extends BaseComponentProps {
  header: Nullable<ArchivePackHeader>;
  entryPointDescription: string;
  isDisabled?: boolean;
  onChange: (header: Nullable<ArchivePackHeader>) => void;
}

/**
 * Fields of the archive header: the entry point, mounting at startup and the custom values.
 */
export function ArchiveHeaderFields({
  "data-testid": dataTestId = "archive-header-fields",
  id,
  className,
  header,
  entryPointDescription,
  isDisabled,
  onChange,
}: IArchiveHeaderFieldsProps): ReactElement {
  const generatedId: string = useId();
  const controlId: string = id ?? generatedId;
  const entryPoint: Nullable<string> = readHeaderValue(header, HEADER_ENTRY_POINT);
  const isAutoLoad: boolean = readHeaderFlag(header, HEADER_AUTO_LOAD);

  return (
    <Stack data-testid={dataTestId} id={id} className={className} spacing={2}>
      <FormRow label={"Entry point"} description={entryPointDescription} controlId={`${controlId}-entry-point`}>
        <TextField
          id={`${controlId}-entry-point`}
          size={"small"}
          fullWidth
          disabled={isDisabled}
          value={entryPoint ?? ""}
          placeholder={DEFAULT_ENTRY_POINT}
          onChange={(event: ChangeEvent<HTMLInputElement>) =>
            onChange(writeHeaderValue(header, HEADER_ENTRY_POINT, event.target.value))
          }
        />
      </FormRow>

      <SwitchFormRow
        id={`${controlId}-auto-load`}
        label={"Mount at startup"}
        description={"Whether the engine loads these volumes on its own"}
        isChecked={isAutoLoad}
        isDisabled={isDisabled}
        onChange={(isChecked: boolean) => onChange(writeHeaderFlag(header, HEADER_AUTO_LOAD, isChecked))}
      />

      <ArchiveHeaderEntries header={header} isDisabled={isDisabled} onChange={onChange} />
    </Stack>
  );
}
