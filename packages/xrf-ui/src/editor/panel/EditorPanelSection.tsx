import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEditorPanelSectionProps extends BaseComponentProps {
  title: ReactNode;
  /** Note that tells this section from a similar one. */
  caption?: ReactNode;
  /** Icon actions on the whole section, at the end of its title line. */
  actions?: ReactNode;
  children: ReactNode;
  /**
   * Whether the section takes the panel's remaining height, for content that scrolls on its own.
   */
  isFilling?: boolean;
}

/**
 * Titled section of a panel's rows, divided from a section directly before it.
 *
 * Rows adapt to the section's width through the `@max-row/section` container query.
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
