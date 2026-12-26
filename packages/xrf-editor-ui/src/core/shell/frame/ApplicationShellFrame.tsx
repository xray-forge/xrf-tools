import { useOnCommand, useOnQuery } from "@wirestate/react";
import { ErrorBoundary, IErrorBoundaryFallbackProps } from "@xrf/react/error-boundary";
import { Nullable } from "@xrf/types";
import { EditorToolbarHostContext } from "@xrf/ui/editor/toolbar";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode, Suspense, useCallback, useState } from "react";
import { flushSync } from "react-dom";
import { useLocation } from "react-router-dom";

import {
  APPLICATION_SOURCE,
  ENotificationSeverity,
  TEmitNotification,
  useEmitNotification,
} from "@/core/notifications/lib";
import { useCurrentTool } from "@/core/routing/current-tool.context";
import { IToolDescriptor } from "@/core/routing/tool";
import { ToolLoader } from "@/core/shell/chrome/ToolLoader";
import { TShellContributionTool } from "@/core/shell/contributions/shell-contributions";
import { useShellContributionTool } from "@/core/shell/contributions/use-shell-contributions";
import { ToolCrash } from "@/core/shell/error/ToolCrash";
import { ToolScope } from "@/core/shell/frame/ToolScope";
import { useShellToolRoute } from "@/core/shell/frame/use-shell-tool-route";
import { useIsToolBusy } from "@/core/shell/lifecycle";
import { useShellOwnMenus } from "@/core/shell/menu/use-shell-own-menus";
import { ApplicationPanelSlot } from "@/core/shell/panels/ApplicationPanelSlot";
import { ApplicationPanelStripe } from "@/core/shell/panels/ApplicationPanelStripe";
import {
  IPanelSetActiveCommand,
  IPanelSideCommand,
  PANEL_ACTIVE_QUERY,
  PANEL_CLOSE_COMMAND,
  PANEL_SET_ACTIVE_COMMAND,
} from "@/core/shell/panels/panel-messages";
import { ApplicationRail } from "@/core/shell/panels/rail";
import { TFrameSides, useFrameSides } from "@/core/shell/panels/use-frame-sides";
import { useShellOwnPanels } from "@/core/shell/panels/use-shell-own-panels";
import { ApplicationStatusBar } from "@/core/shell/status-bar/ApplicationStatusBar";
import { ApplicationTitleBar } from "@/core/shell/title-bar/ApplicationTitleBar";

interface IApplicationShellFrameProps extends BaseComponentProps {
  children: ReactNode;
}

/**
 * Window frame: the rail and its panel on the left, a panel and its stripe on the right, the status bar at the bottom.
 */
export function ApplicationShellFrame({
  "data-testid": dataTestId = "application-shell-frame",
  id = "application-shell-frame",
  className,
  children,
}: IApplicationShellFrameProps): ReactElement {
  const tool: Nullable<IToolDescriptor> = useCurrentTool();
  const toolKey: TShellContributionTool = useShellContributionTool();
  const notify: TEmitNotification = useEmitNotification();
  const sides: TFrameSides = useFrameSides();

  const { pathname } = useLocation();

  const isBusy: boolean = useIsToolBusy();

  // Element the active tool portals its toolbar into.
  const [toolbarHost, setToolbarHost] = useState<Nullable<HTMLElement>>(null);

  const onError = useCallback((props: IErrorBoundaryFallbackProps) => <ToolCrash {...props} />, []);

  const onCaught = useCallback(
    (error: Error, componentStack: Nullable<string>) =>
      notify({
        details: componentStack ? `${error.message}\n${componentStack}` : error.message,
        severity: ENotificationSeverity.ERROR,
        source: tool?.id ?? APPLICATION_SOURCE,
        title: "The interface crashed and was replaced",
      }),
    [tool, notify]
  );

  // The shell publishes its own entries and panels under its own key, as a tool does.
  useShellOwnPanels();
  useShellOwnMenus();
  useShellToolRoute();

  // Flushed, so a panel's content is mounted when the command returns to its caller.
  useOnCommand(PANEL_SET_ACTIVE_COMMAND, ({ side, panelId }: IPanelSetActiveCommand) =>
    flushSync(() => sides[side].onOpenPanel(panelId))
  );

  // Toggling the open panel closes its side.
  useOnCommand(PANEL_CLOSE_COMMAND, ({ side }: IPanelSideCommand) => {
    const { activePanelId, onTogglePanel } = sides[side];

    if (activePanelId) {
      onTogglePanel(activePanelId);
    }
  });

  useOnQuery(PANEL_ACTIVE_QUERY, ({ side }: IPanelSideCommand) => sides[side].activePanelId);

  return (
    <EditorToolbarHostContext.Provider value={toolbarHost}>
      <div
        data-testid={dataTestId}
        id={id}
        className={cn("flex h-full w-full flex-col flex-nowrap surface-frame", className)}
      >
        <ApplicationTitleBar toolbarRef={setToolbarHost} isBusy={isBusy} />

        <div className={"flex min-h-0 grow flex-nowrap"}>
          <ApplicationRail frameSide={sides.left} />

          <div className={"flex min-h-0 min-w-0 grow overflow-hidden rounded-surface border border-divider"}>
            <ErrorBoundary resetKey={pathname} fallback={onError} onCaught={onCaught}>
              <Suspense key={toolKey} fallback={<ToolLoader />}>
                <ToolScope tool={tool}>
                  <ApplicationPanelSlot frameSide={sides.left} />

                  <div className={"flex min-h-0 min-w-0 grow overflow-hidden"}>
                    <ErrorBoundary resetKey={pathname} fallback={onError} onCaught={onCaught}>
                      {children}
                    </ErrorBoundary>
                  </div>

                  <ApplicationPanelSlot frameSide={sides.right} />
                </ToolScope>
              </Suspense>
            </ErrorBoundary>
          </div>

          <ApplicationPanelStripe frameSide={sides.right} />
        </div>

        <ApplicationStatusBar />
      </div>
    </EditorToolbarHostContext.Provider>
  );
}
