import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { useCallback, useEffect } from "react";
import { NavigateFunction, useLocation, useNavigate } from "react-router-dom";

import { useCurrentTool } from "@/core/routing/current-tool.context";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { IToolDescriptor } from "@/core/routing/tool";

/**
 * Keeps the shell's open tool in step with the route, and lets the shell leave a tool through the router.
 */
export function useShellToolRoute(): void {
  const shellToolService: ShellToolService = useInjection(ShellToolService);
  const tool: Nullable<IToolDescriptor> = useCurrentTool();
  const navigate: NavigateFunction = useNavigate();

  const { pathname } = useLocation();

  // A mistyped URL opens no tool either, but it is not the home screen.
  const isHome: boolean = !tool && pathname === "/";

  const onLeave = useCallback(() => navigate("/", { replace: true }), [navigate]);

  useEffect(() => shellToolService.follow(tool, isHome, onLeave), [shellToolService, tool, isHome, onLeave]);

  useEffect(() => () => shellToolService.release(onLeave), [shellToolService, onLeave]);
}
