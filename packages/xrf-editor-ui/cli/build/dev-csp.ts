import * as fs from "node:fs";
import { type ServerResponse } from "node:http";
import * as path from "node:path";

import { type Connect, type Plugin, type PreviewServer, type ViteDevServer } from "vite";

/**
 * Content Security Policy as Tauri's configuration writes it: a header value, or the sources of each directive.
 */
type TTauriCsp = string | Record<string, string | Array<string>>;

/**
 * Path of the application's Tauri configuration, whose `app.security.csp` is the release policy.
 */
const TAURI_CONFIG: string = path.resolve(import.meta.dirname, "../../../../bin/xrf-editor/tauri.conf.json");

/**
 * Splits the sources of a directive, given as one string or a list, into single sources.
 */
function splitSources(sources: string | ReadonlyArray<string>): Array<string> {
  return (typeof sources === "string" ? [sources] : [...sources]).flatMap((it) => it.split(/\s+/)).filter(Boolean);
}

/**
 * Reads the sources of each directive, in the policy's order.
 */
function readDirectives(policy: TTauriCsp): Map<string, Array<string>> {
  if (typeof policy !== "string") {
    return new Map(Object.entries(policy).map(([directive, sources]) => [directive, splitSources(sources)]));
  }

  return new Map(
    policy
      .split(";")
      .map((directive: string) => splitSources(directive))
      .filter((parts: Array<string>) => parts.length > 0)
      .map(([directive, ...sources]) => [directive, sources])
  );
}

/**
 * Adds to the release policy what Vite needs: its inline module preamble and its hot-reload socket.
 *
 * @param policy - Release policy, as Tauri's configuration writes it.
 * @param port - Port the server listens on.
 * @returns Development policy as a header value: `directive sources; directive sources`.
 */
export function toDevCsp(policy: TTauriCsp, port: number): string {
  const directives: Map<string, Array<string>> = readDirectives(policy);

  for (const [directive, source] of [
    ["script-src", "'unsafe-inline'"],
    ["connect-src", `ws://localhost:${port}`],
  ]) {
    // A missing directive falls back to `default-src`, so it starts from those sources.
    const sources: Array<string> = directives.get(directive) ?? [...(directives.get("default-src") ?? [])];

    directives.set(directive, sources.includes(source) ? sources : [...sources, source]);
  }

  return [...directives].map(([directive, sources]) => [directive, ...sources].join(" ")).join("; ");
}

/**
 * Creates a plugin that sends the development policy with every response of the dev and preview servers.
 *
 * Tauri sets the policy only on assets served through its own protocol. Without this plugin a page served by Vite runs
 * under no policy, and a violation first shows in a release build.
 */
export function devCspPlugin(): Plugin {
  function apply(server: ViteDevServer | PreviewServer, port: number): void {
    const config: { app?: { security?: { csp?: TTauriCsp } } } = JSON.parse(fs.readFileSync(TAURI_CONFIG, "utf8"));
    const policy = config.app?.security?.csp;

    if (!policy) {
      return;
    }

    const header: string = toDevCsp(policy, port);

    server.middlewares.use((_: Connect.IncomingMessage, response: ServerResponse, next: Connect.NextFunction) => {
      response.setHeader("Content-Security-Policy", header);
      next();
    });
  }

  return {
    name: "xrf-dev-csp",
    configureServer: (server: ViteDevServer) => apply(server, server.config.server.port),
    configurePreviewServer: (server: PreviewServer) => apply(server, server.config.preview.port),
  };
}
