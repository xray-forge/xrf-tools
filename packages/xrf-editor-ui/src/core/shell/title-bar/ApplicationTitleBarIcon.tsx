import { XrfMark } from "@xrf/ui/brand";
import { ReactElement } from "react";

import { getBuildKind, PRODUCT_NAME } from "@/core/configs";

/**
 * Application mark at the start of the title bar.
 *
 * It has an accessible name, since nothing else in the bar names the application.
 */
export function ApplicationTitleBarIcon(): ReactElement {
  // The width of 8 + 20 + 8 matches the rail, so the mark is centred over the rail's buttons.
  return (
    <XrfMark
      data-testid={"application-title-bar-icon"}
      className={"mx-2"}
      core={getBuildKind()}
      size={20}
      title={PRODUCT_NAME}
    />
  );
}
