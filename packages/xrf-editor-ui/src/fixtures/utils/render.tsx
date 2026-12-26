import { render, RenderResult } from "@testing-library/react";
import { Container, ContainerConfig } from "@wirestate/core";
import { ContainerProvider } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { Fragment, PropsWithChildren, ReactElement, ReactNode } from "react";
import { MemoryRouter, useLocation } from "react-router-dom";

import { ApplicationProvider } from "@/ApplicationProvider";
import { createContainerPlugins, ROOT_BINDINGS } from "@/core/container";
import { CurrentToolProvider } from "@/core/routing/current-tool.context";
import { IToolDescriptor } from "@/core/routing/tool";
import { IShellContributed, useShellContributions } from "@/core/shell/contributions";
import { ToolLeaveDialog } from "@/core/shell/lifecycle";
import { IShellPanel, selectPanelsOnSide } from "@/core/shell/panels/shell-panel";
import { TOOL_CATALOG } from "@/ToolCatalog";

export interface IRenderOptions {
  /** Initial route, which also selects the current tool. */
  route?: string;
  /** Services to provide to components that use `useInjection`. */
  bindings?: ContainerConfig["bindings"];
  /** Existing container to provide instead of creating one from `bindings`. */
  container?: Container;
  /** Whether the subject renders the shell outlets itself, so the panel outlet and the leave dialog are omitted. */
  hasShell?: boolean;
  /** Whether to mount everything twice, as a development build does. */
  isStrict?: boolean;
}

/**
 * Outlet for the left panels of the open tool and the shell, in place of `ApplicationPanelSlot`.
 */
function LeftPanelsOutlet(): ReactElement {
  const { shell, tool }: IShellContributed<IShellPanel> = useShellContributions("panels");

  return (
    <>
      {selectPanelsOnSide([...tool, ...shell], "left").map((panel: IShellPanel) => (
        <Fragment key={panel.id}>{panel.render()}</Fragment>
      ))}
    </>
  );
}

/**
 * Renders content with the application's providers.
 *
 * @param ui - Content to render.
 * @param options - Route, services and mounting options.
 * @param options.route - Initial route.
 * @param options.bindings - Services added to the root ones.
 * @param options.container - Existing container to provide instead of creating one from `bindings`.
 * @param options.hasShell - Whether the subject renders the shell outlets itself.
 * @param options.isStrict - Whether to mount everything twice.
 */
export function renderWithProviders(
  ui: ReactNode,
  { route = "/", bindings = [], container, hasShell = false, isStrict = false }: IRenderOptions = {}
): RenderResult {
  const config: ContainerConfig = {
    bindings: [...ROOT_BINDINGS, ...bindings.filter((it) => !ROOT_BINDINGS.includes(it))],
    plugins: createContainerPlugins(),
  };

  function TestRouter({ children }: PropsWithChildren): ReactElement {
    return <MemoryRouter initialEntries={[route]}>{children}</MemoryRouter>;
  }

  function TestCurrentTool({ children }: PropsWithChildren): ReactElement {
    const { pathname } = useLocation();
    const tool: Nullable<IToolDescriptor> = TOOL_CATALOG.findToolByPath(pathname);

    return <CurrentToolProvider tool={tool}>{children}</CurrentToolProvider>;
  }

  function TestContainer({ children }: PropsWithChildren): ReactElement {
    return container ? (
      <ContainerProvider container={container}>{children}</ContainerProvider>
    ) : (
      <ContainerProvider config={config}>{children}</ContainerProvider>
    );
  }

  function Wrapper({ children }: PropsWithChildren): ReactElement {
    return (
      <ApplicationProvider router={TestRouter}>
        <TestCurrentTool>
          <TestContainer>
            {children}

            {hasShell ? null : <LeftPanelsOutlet />}

            {hasShell ? null : <ToolLeaveDialog />}
          </TestContainer>
        </TestCurrentTool>
      </ApplicationProvider>
    );
  }

  const result: RenderResult = render(<>{ui}</>, { wrapper: Wrapper, reactStrictMode: isStrict });

  // Wrapped in the same fragment as the first render, or React would remount the subject and lose its state.
  return { ...result, rerender: (next: ReactNode): void => result.rerender(<>{next}</>) };
}
