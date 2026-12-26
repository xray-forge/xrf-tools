import { Nullable } from "@xrf/types";
import { ReactElement } from "react";
import { Route, Routes, useLocation } from "react-router-dom";

import { HomeScreen } from "@/core/home";
import { CurrentToolProvider } from "@/core/routing/current-tool.context";
import { IToolDescriptor } from "@/core/routing/tool";
import { NavigationError } from "@/core/shell/error/NavigationError";
import { ApplicationShell } from "@/core/shell/frame/ApplicationShell";

import { TOOL_CATALOG } from "./ToolCatalog";

/**
 * Routes of the tools, inside the window frame that stays mounted across them.
 */
export function ApplicationRouter(): ReactElement {
  const { pathname } = useLocation();

  const tool: Nullable<IToolDescriptor> = TOOL_CATALOG.findToolByPath(pathname);

  return (
    <CurrentToolProvider tool={tool}>
      <ApplicationShell>
        <Routes>
          <Route path={"/"} element={<HomeScreen tools={TOOL_CATALOG.tools} groups={TOOL_CATALOG.groups} />} />

          {TOOL_CATALOG.tools.map(({ path, Component }: IToolDescriptor) => (
            <Route key={path} path={`${path}/*`} element={<Component />} />
          ))}

          <Route path={"*"} element={<NavigationError />} />
        </Routes>
      </ApplicationShell>
    </CurrentToolProvider>
  );
}
