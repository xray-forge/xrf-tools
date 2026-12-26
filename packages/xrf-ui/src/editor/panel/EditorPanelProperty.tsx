import { splitAfterSeparators } from "@xrf/path";
import { Nullable } from "@xrf/types";
import { Fragment, ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Link, Typography } from "#/typography";

/**
 * Renders a path with a line break opportunity after each separator, so it does not wrap inside a name.
 *
 * A single name longer than the panel still wraps by `overflow-wrap`.
 */
function toBreakableSegments(value: string): ReactNode {
  const segments: Array<string> = splitAfterSeparators(value);

  if (segments.length < 2) {
    return value;
  }

  return segments.map((segment: string, index: number) => (
    <Fragment key={index}>
      {segment}
      <wbr />
    </Fragment>
  ));
}

export interface IEditorPanelPropertyProps extends BaseComponentProps {
  label: string;
  value: ReactNode;
  /** Note that qualifies the value, such as the source of a number. */
  caption?: ReactNode;
  /** Address outside the application that the value links to, opened in the system browser. */
  href?: Nullable<string>;
  /** Whether the value uses the font of identifiers and paths; a string then wraps after its separators. */
  isMonospace?: boolean;
  /** Whether the label takes its own column beside the value once the window is wide enough. */
  isInline?: boolean;
}

/**
 * Muted label with its value, stacked for narrow panels or side by side in a reading column.
 */
export function EditorPanelProperty({
  "data-testid": dataTestId = "editor-panel-property",
  id,
  className,
  label,
  value,
  caption,
  href = null,
  isMonospace = false,
  isInline = false,
}: IEditorPanelPropertyProps): ReactElement {
  const content: ReactNode = isMonospace && typeof value === "string" ? toBreakableSegments(value) : value;

  return (
    <dl
      data-testid={dataTestId}
      id={id}
      className={cn(
        "m-0 min-w-0 gap-panel-property-gap py-panel-property leading-panel",
        isInline ? "grid grid-cols-1 sm:grid-cols-[var(--container-reading-label)_1fr]" : null,
        className
      )}
      style={isInline ? undefined : { display: "flex", flexDirection: "column" }}
    >
      <Typography
        className={"max-w-full min-w-0 leading-panel wrap-anywhere text-text-secondary"}
        component={"dt"}
        variant={"caption"}
      >
        {label}
      </Typography>

      <dd className={"m-0 max-w-full"} style={{ width: "100%", minWidth: 0, textAlign: "start" }}>
        <Typography
          className={cn("leading-panel wrap-anywhere whitespace-pre-wrap", isMonospace ? "monospace" : null)}
          component={"div"}
          variant={"body2"}
        >
          {href ? (
            <Link href={href} target={"_blank"} rel={"noreferrer"}>
              {content}
            </Link>
          ) : (
            content
          )}
        </Typography>

        {caption ? (
          <Typography className={"block wrap-anywhere text-text-disabled"} component={"div"} variant={"caption"}>
            {caption}
          </Typography>
        ) : null}
      </dd>
    </dl>
  );
}
