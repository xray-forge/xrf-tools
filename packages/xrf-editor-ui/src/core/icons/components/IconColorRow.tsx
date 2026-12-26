import { comparer } from "@wirestate/mobx";
import { EditorPopoverVectorRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback } from "react";

import { TIconColor, toIconColor } from "@/core/icons/lib/icon-settings";

interface IIconColorRowProps extends BaseComponentProps {
  value: TIconColor;
  /** Colour a reset restores. */
  fallback: TIconColor;
  onChange: (value: TIconColor) => void;
}

/**
 * Row editing the colour of one of an icon's lights.
 */
export function IconColorRow({
  "data-testid": dataTestId = "icon-color-row",
  id,
  className,
  value,
  fallback,
  onChange,
}: IIconColorRowProps): ReactElement {
  const onReset = useCallback(() => onChange(fallback), [fallback, onChange]);

  return (
    <EditorPopoverVectorRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Colour"}
      value={value}
      isColor
      onReset={comparer.structural(value, fallback) ? undefined : onReset}
      resetLabel={"Reset to the default colour"}
      onChange={(chosen) => onChange(toIconColor(chosen))}
    />
  );
}
