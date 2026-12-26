import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Maybe } from "@xrf/types";
import { Button, IconButton } from "@xrf/ui/button";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert, CircularProgress } from "@xrf/ui/feedback";
import { FormCommitContext, IFormCommitRegistry, useFormCommitRegistry } from "@xrf/ui/form/commit";
import { ExpandLessIcon } from "@xrf/ui/icons/expand-less";
import { ExpandMoreIcon } from "@xrf/ui/icons/expand-more";
import { Card } from "@xrf/ui/layout/card";
import { Tooltip } from "@xrf/ui/overlay";
import { FORM_SURFACE_SX } from "@xrf/ui/theme/sx";
import { Typography } from "@xrf/ui/typography";
import { FormEvent, KeyboardEvent, ReactElement, ReactNode, useCallback, useEffect, useRef, useState } from "react";
import { NavigateFunction, useNavigate } from "react-router-dom";

import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { useRequestLeave, useToolBusy } from "@/core/shell/lifecycle";

export interface IPickerFormProps extends BaseComponentProps {
  title?: ReactNode;
  /** One line on what the command reads and writes. */
  description?: ReactNode;
  /** Parameter rows. */
  children?: ReactNode;
  submitLabel?: string;
  isSubmitDisabled?: boolean;
  /** Follow-up actions beside the primary one, such as opening an output directory. */
  secondaryActions?: ReactNode;
  isLoading?: boolean;
  error?: Maybe<ReactNode>;
  /** Progress or outcome of the run, for a screen without a result; a result states its own outcome. */
  status?: Maybe<ReactNode>;
  result?: Maybe<ReactNode>;
  onSubmit?: () => void;
}

/**
 * Shared layout of the screens that pick paths, run a command and show its output.
 */
export function PickerForm({
  "data-testid": dataTestId,
  id,
  className,
  title,
  description,
  children,
  submitLabel,
  isSubmitDisabled,
  onSubmit,
  secondaryActions,
  error,
  isLoading,
  status,
  result,
}: IPickerFormProps): ReactElement {
  const log: Logger = useLogger(__MODULE_NAME__);
  const navigate: NavigateFunction = useNavigate();

  // The rows register their fields here, so a submit commits the values that were actually used.
  const fields: IFormCommitRegistry = useFormCommitRegistry();

  const parametersRef = useRef<HTMLDivElement>(null);
  const [isCollapsed, setCollapsed] = useState<boolean>(false);

  const hasUserExpanded = useRef<boolean>(false);
  const hasResult: boolean = Boolean(result);

  const requestLeave = useRequestLeave();

  const onToggleCollapsed = useCallback(() => {
    setCollapsed((it) => {
      if (it) {
        hasUserExpanded.current = true;
      }

      return !it;
    });
  }, []);

  const onFormSubmit = useCallback(
    (event: FormEvent) => {
      log.info("Submit form:", { fields });

      event.preventDefault();

      if (onSubmit && !isSubmitDisabled && !isLoading) {
        fields.commit();
        onSubmit();
      }
    },
    [log, onSubmit, isSubmitDisabled, isLoading, fields]
  );

  const onLeave = useCallback(() => {
    log.info("Requesting leave");

    requestLeave(() => navigate("/", { replace: true }));
  }, [log, navigate, requestLeave]);

  const onFormKeyDown = useCallback(
    (event: KeyboardEvent) => {
      // Escape leaves as the Back button does, unless a command is running.
      if (event.key === "Escape" && !isLoading) {
        onLeave();
      }
    },
    [isLoading, onLeave]
  );

  // Focuses the first empty field.
  useEffect(() => {
    const inputs: Array<HTMLInputElement> = Array.from(parametersRef.current?.querySelectorAll("input") ?? []);

    inputs.find((input) => !input.value)?.focus();
  }, []);

  // Folds the form when a result appears, unless the user reopened it. Depends on whether there is a result, not on its
  // identity, so a re-run does not fold a form opened by hand.
  useEffect(() => {
    if (hasResult && !hasUserExpanded.current) {
      setCollapsed(true);
    }

    if (!hasResult) {
      setCollapsed(false);
    }
  }, [hasResult]);

  // Blocks leaving the tool, not only this form's controls.
  useToolBusy(Boolean(isLoading));

  return (
    <EditorLayout data-testid={dataTestId} id={id} className={className} toolbar={<EditorToolbar />}>
      <form
        noValidate={true}
        className={"flex h-full min-h-0 w-full flex-col overflow-y-auto"}
        onSubmit={onFormSubmit}
        onKeyDown={onFormKeyDown}
      >
        <div className={result ? "flex shrink-0 justify-center p-6 pb-4" : "flex shrink-0 justify-center p-6"}>
          <Card
            className={"relative flex w-full max-w-reading flex-col gap-6 p-6"}
            sx={FORM_SURFACE_SX}
            variant={"elevation"}
            elevation={0}
          >
            <div className={"flex items-start gap-2"}>
              <div className={"min-w-0 grow"}>
                {title ? (
                  <Typography component={"h1"} variant={"subtitle1"}>
                    {title}
                  </Typography>
                ) : null}

                {description ? (
                  <Typography className={"mt-0.5 text-text-secondary"} variant={"body2"}>
                    {description}
                  </Typography>
                ) : null}
              </div>

              {result ? (
                <Tooltip title={isCollapsed ? "Show parameters" : "Hide parameters"}>
                  <IconButton
                    aria-label={isCollapsed ? "Show parameters" : "Hide parameters"}
                    className={"shrink-0"}
                    onClick={onToggleCollapsed}
                  >
                    {isCollapsed ? <ExpandMoreIcon /> : <ExpandLessIcon />}
                  </IconButton>
                </Tooltip>
              ) : null}
            </div>

            {isCollapsed ? null : (
              <div ref={parametersRef} className={"flex flex-col gap-6"}>
                <FormCommitContext.Provider value={fields}>{children}</FormCommitContext.Provider>

                {error ? (
                  <Alert severity={"error"} variant={"outlined"}>
                    {String(error)}
                  </Alert>
                ) : null}
              </div>
            )}

            {status ? <div>{status}</div> : null}

            <div className={"flex items-center gap-2"}>
              <Button type={"button"} color={"inherit"} disabled={isLoading} onClick={onLeave}>
                Back
              </Button>

              <div className={"grow"} />

              {secondaryActions}

              {submitLabel ? (
                <Button
                  type={"submit"}
                  variant={"contained"}
                  disabled={isSubmitDisabled || isLoading}
                  startIcon={
                    isLoading ? (
                      <CircularProgress
                        className={"invisible animate-delayed-reveal-short"}
                        size={16}
                        color={"inherit"}
                      />
                    ) : undefined
                  }
                >
                  {submitLabel}
                </Button>
              ) : null}
            </div>
          </Card>
        </div>

        {result ? <div className={"mb-6 flex min-h-95 grow flex-col overflow-hidden px-6"}>{result}</div> : null}
      </form>
    </EditorLayout>
  );
}
