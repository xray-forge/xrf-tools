import { BaseComponentProps } from "@xrf/ui/element-types";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

export interface IVisualMotionNamesProps extends BaseComponentProps {
  names: Array<string>;
}

/**
 * List of motion names, wrapped instead of truncated because the end of a name identifies it.
 */
export function VisualMotionNames({
  "data-testid": dataTestId = "visual-motion-names",
  id,
  className,
  names,
}: IVisualMotionNamesProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={className}>
      {names.map((name) => (
        <Typography key={name} className={"py-0.75 leading-panel break-all"} variant={"body2"}>
          {name}
        </Typography>
      ))}
    </div>
  );
}
