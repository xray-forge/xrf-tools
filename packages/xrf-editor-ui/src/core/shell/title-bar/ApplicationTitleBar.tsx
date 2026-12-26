import { BaseComponentProps } from "@xrf/ui/element-types";
import { LinearProgress } from "@xrf/ui/feedback";
import { WindowControls } from "@xrf/ui/shell/window-controls";
import { cn } from "@xrf/ui/theme";
import { ReactElement, Ref } from "react";

import { ApplicationMenu } from "@/core/shell/title-bar/ApplicationMenu";
import { ApplicationTitleBarIcon } from "@/core/shell/title-bar/ApplicationTitleBarIcon";
import { IWindowControls, useWindowControls } from "@/lib/tauri/use-window-controls";

interface IApplicationTitleBarProps extends BaseComponentProps {
  /** Element the active tool portals its toolbar into. */
  toolbarRef?: Ref<HTMLDivElement>;
  /** Whether the bar shows a progress line for running work. */
  isBusy?: boolean;
}

/**
 * Title bar of the window: the application mark, the menu, the active tool's toolbar and the window controls.
 */
export function ApplicationTitleBar({
  "data-testid": dataTestId = "application-title-bar",
  id = "application-title-bar",
  className,
  toolbarRef,
  isBusy,
}: IApplicationTitleBarProps): ReactElement {
  const windowControls: IWindowControls = useWindowControls();

  return (
    <div
      data-testid={dataTestId}
      data-tauri-drag-region={"deep"}
      id={id}
      className={cn(
        "group/caption relative flex h-title-bar min-h-title-bar shrink-0 items-center select-none",
        className
      )}
    >
      <ApplicationTitleBarIcon />

      <ApplicationMenu />

      <div ref={toolbarRef} className={"flex h-full min-w-0 grow items-center"} />

      {/* Hidden outside a Tauri webview, where there is no window to control. */}
      {windowControls.isAvailable ? (
        <WindowControls
          isMaximized={windowControls.isMaximized}
          onMinimize={windowControls.minimize}
          onToggleMaximize={windowControls.toggleMaximize}
          onClose={windowControls.close}
        />
      ) : null}

      {isBusy ? (
        <LinearProgress className={"invisible absolute right-0 bottom-0 left-0 h-0.5 animate-delayed-reveal"} />
      ) : null}
    </div>
  );
}
