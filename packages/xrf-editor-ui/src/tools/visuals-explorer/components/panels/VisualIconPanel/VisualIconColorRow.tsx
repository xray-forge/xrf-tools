import { comparer } from "@wirestate/mobx";
import { EditorPopoverVectorRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback } from "react";

import { toVisualIconColor, TVisualIconColor } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

interface IVisualIconColorRowProps extends BaseComponentProps {
  value: TVisualIconColor;
  /** What it goes back to. */
  fallback: TVisualIconColor;
  onChange: (value: TVisualIconColor) => void;
}

/**
 * The colour of one of an icon's lights.
 */
export function VisualIconColorRow({
  "data-testid": dataTestId = "visual-icon-color-row",
  id,
  className,
  value,
  fallback,
  onChange,
}: IVisualIconColorRowProps): ReactElement {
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
      onChange={(chosen) => onChange(toVisualIconColor(chosen))}
    />
  );
}
