import { ChoiceFormRow, IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { ReactElement } from "react";

import { EConfigsDialect } from "@/core/ltx/lib/dialect";

const DIALECT_OPTIONS: ReadonlyArray<IChoiceFormRowOption<EConfigsDialect>> = [
  { value: EConfigsDialect.LTX, label: "LTX" },
  { value: EConfigsDialect.DLTX, label: "DLTX" },
];

interface IConfigsDialectFormRowProps {
  isDltx: boolean;
  isDisabled?: boolean;
  onChange: (isDltx: boolean) => void;
}

/**
 * Form row that selects the dialect used to read a configuration tree.
 */
export function ConfigsDialectFormRow({ isDltx, isDisabled, onChange }: IConfigsDialectFormRowProps): ReactElement {
  return (
    <ChoiceFormRow
      label={"Dialect"}
      description={"LTX uses standard rules; DLTX applies the mod_*.ltx patches the extended engine reads"}
      options={DIALECT_OPTIONS}
      value={isDltx ? EConfigsDialect.DLTX : EConfigsDialect.LTX}
      isDisabled={isDisabled}
      onChange={(dialect) => onChange(dialect === EConfigsDialect.DLTX)}
    />
  );
}
