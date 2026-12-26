import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { useRootProbe } from "@/core/assets/lib/use-root-probe";
import { PathFormRow } from "@/core/ui/form/PathFormRow";
import { IPathField } from "@/core/ui/form/use-path-field";

interface IAssetRootFormRowProps extends BaseComponentProps {
  field: IPathField;
  isDisabled?: boolean;
}

/**
 * Row for an additional tree, searched after the opened one, with what the backend recognized in the directory.
 */
export function AssetRootFormRow({
  "data-testid": dataTestId = "asset-root-form-row",
  id,
  className,
  field,
  isDisabled,
}: IAssetRootFormRowProps): ReactElement {
  const fact: Nullable<string> = useRootProbe(field.error ? null : field.value);

  return (
    <PathFormRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Also search in"}
      description={
        "A game installation or another game data tree, searched after the one above. Leave empty to read only what " +
        "you opened."
      }
      isRequired={false}
      fact={fact}
      field={field}
      isDisabled={isDisabled}
    />
  );
}
