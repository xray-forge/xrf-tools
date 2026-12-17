import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEditorPanelSectionProps extends BaseComponentProps {
  title: ReactNode;
  /** What distinguishes this group from a similar one beside it. */
  caption?: ReactNode;
  /** What acts on the group as a whole, icon actions at the end of its title line. */
  actions?: ReactNode;
  children: ReactNode;
  /**
   * Takes the height the panel has left over, for content that scrolls on its own rather than flowing.
   */
  isFilling?: boolean;
}

/**
 * A titled group of rows, laid out by the theme's `panel-section`: ruled off from a group directly before it, and at
 * the panel's content inset after anything else. Its rows lay themselves out by the width it has (`@max-row/section`).
 */
export function EditorPanelSection({
  "data-testid": dataTestId = "editor-panel-section",
  id,
  className,
  title,
  caption,
  actions,
  children,
  isFilling,
}: IEditorPanelSectionProps): ReactElement {
  const heading: ReactElement = (
    <Typography className={"min-w-0 wrap-anywhere text-text-secondary"} component={"h3"} variant={"overline"}>
      {title}
    </Typography>
  );

  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("panel-section", isFilling ? "flex min-h-0 grow flex-col" : null, className)}
    >
      {actions ? (
        <div className={"flex items-center justify-between gap-1"}>
          {heading}
          <div className={"flex shrink-0 items-center"}>{actions}</div>
        </div>
      ) : (
        heading
      )}

      {caption ? (
        <Typography className={"block wrap-anywhere text-text-disabled"} variant={"caption"}>
          {caption}
        </Typography>
      ) : null}

      <div className={cn("@container/section mt-panel-section-gap min-w-0", isFilling ? "min-h-0 grow" : null)}>
        {children}
      </div>
    </div>
  );
}
