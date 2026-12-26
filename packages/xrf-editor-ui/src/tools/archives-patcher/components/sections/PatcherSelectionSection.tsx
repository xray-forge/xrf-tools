import { ArchivePatchConfig } from "@xrf/ipc/types/xrf-archive-pack";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { StringListFormRow } from "@xrf/ui/form/string-list-row";
import { Stack } from "@xrf/ui/layout/stack";
import { ReactElement } from "react";

interface IPatcherSelectionSectionProps extends BaseComponentProps {
  config: ArchivePatchConfig;
  isDisabled?: boolean;
  onChange: (patch: Partial<ArchivePatchConfig>) => void;
}

/**
 * Section for the files the comparison includes.
 */
export function PatcherSelectionSection({
  "data-testid": dataTestId = "patcher-selection-section",
  id,
  className,
  config,
  isDisabled,
  onChange,
}: IPatcherSelectionSectionProps): ReactElement {
  return (
    <Stack data-testid={dataTestId} id={id} className={className} spacing={2}>
      <StringListFormRow
        label={"Only compare"}
        description={"Logical prefixes the comparison is restricted to, such as configs"}
        values={config.include}
        addLabel={"Add prefix"}
        emptyLabel={"The whole of both sides is compared."}
        placeholder={"configs"}
        isDisabled={isDisabled}
        onChange={(include: Array<string>) => onChange({ include })}
      />

      <StringListFormRow
        label={"Ignore"}
        description={"Logical prefixes dropped from the comparison, applied after the restriction above"}
        values={config.ignore}
        addLabel={"Add prefix"}
        emptyLabel={"Nothing is ignored."}
        placeholder={"configs\\text"}
        isDisabled={isDisabled}
        onChange={(ignore: Array<string>) => onChange({ ignore })}
      />

      <StringListFormRow
        label={"Exclude extensions"}
        description={"Extension patterns that keep a file out of the comparison, matched with the dot"}
        values={config.excludeExtensions}
        addLabel={"Add pattern"}
        emptyLabel={"Every extension is compared."}
        placeholder={"*.txt"}
        isDisabled={isDisabled}
        onChange={(excludeExtensions: Array<string>) => onChange({ excludeExtensions })}
      />
    </Stack>
  );
}
