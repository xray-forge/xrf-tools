import { resolve } from "node:path";

import { describe, expect, it } from "@jest/globals";

import { type ICliDescription, readCliDescription } from "#/reference/cli/cli-description";
import { type IGameDescription, readGameDescription } from "#/reference/game/game-description";
import type { IReferencePage } from "#/reference/reference-page";
import { listReferencePages } from "#/reference/reference-pages";
import { isWrittenPage } from "#/reference/written-page";

const ROOT: string = resolve(__dirname, "../..");

describe("listReferencePages", () => {
  const cli: ICliDescription = readCliDescription(ROOT);
  const game: IGameDescription = readGameDescription(ROOT);
  const pages: Array<IReferencePage> = listReferencePages(ROOT);

  /** Lists the headings with an address on the pages that start with a path. */
  function listEntries(path: string): Array<string> {
    return pages
      .filter((page) => page.path.startsWith(path))
      .flatMap(({ content }) => content.match(/^#+ .*\}$/gm) ?? []);
  }

  function read(path: string): string {
    return pages.find((page) => page.path === path)?.content ?? "";
  }

  it("gives every page and every entry on it an address of its own", () => {
    expect(new Set(pages.map(({ path }) => path)).size).toBe(pages.length);

    for (const { content, path } of pages) {
      const ids: Array<string> = [...content.matchAll(/^#+ .*\{#(.*)\}$/gm)].map(([, id]) => id);

      expect([path, ids.filter((id, index) => ids.indexOf(id) !== index)]).toEqual([path, []]);
    }
  });

  it("has a page written by hand for each part without a title of its own", () => {
    const parts: Array<string> = pages.filter(({ content }) => !content.startsWith("# ")).map(({ path }) => path);

    expect(parts).toContain("cli/index");
    expect(parts.filter((path) => !isWrittenPage(ROOT, path))).toEqual([]);
  });

  // The types of the descriptions repeat those of the programs, and nothing else holds the two together.
  it("writes no value that a description does not have", () => {
    expect(pages.filter(({ content }) => /\bundefined\b|\[object /.test(content)).map(({ path }) => path)).toEqual([]);
  });

  // VitePress compiles a page as a Vue template, code spans included.
  it("holds no text that Vue would evaluate", () => {
    expect(pages.filter(({ content }) => content.includes("{{")).map(({ path }) => path)).toEqual([]);
  });

  it("describes every command of the CLI with each of its arguments", () => {
    for (const { commands, slug } of cli.groups) {
      for (const command of commands) {
        const path: string = `cli/${slug}/${command.name}`;

        expect(read(path)).toContain(`# \`xrf-cli ${slug} ${command.name}\`\n`);
        expect(listEntries(path)).toEqual(
          expect.arrayContaining(command.arguments.map(({ display, id }) => `### \`${display}\` {#${id}}`))
        );
      }
    }
  });

  it("links a command to the guides of its group that show it", () => {
    expect(read("cli/archive/list")).toContain("\nGuide: [Look into archives](../guides/open-archives.md).\n");
    expect(read("cli/omf/repack")).not.toContain("Guide");
  });

  it("lists every group of the CLI under a category", () => {
    for (const { slug } of cli.groups) {
      expect(read("cli/index")).toContain(`| [\`${slug}\`](./${slug}/index.md) |`);
    }
  });

  it("describes every verb, variable, command, setting, read, function and kind of the game", () => {
    for (const { name, options } of game.launch.verbs) {
      expect(read(`game/command-line/${name}`)).toContain(`# \`xrf-game ${name}\`\n`);

      for (const option of options.filter((option) => option.name !== "help")) {
        expect(read(`game/command-line/${name}`)).toContain(`#${option.name}`);
      }
    }

    const names: Array<[string, Array<string>]> = [
      ["game/console/", game.console.commands.map(({ name }) => `## \`${name}\` {#${name.replaceAll(" ", "-")}}`)],
      ["game/settings/", game.settings.settings.map(({ name }) => `## \`${name}\` {#${name.replaceAll(/[<>]/g, "")}}`)],
      ["game/environment-variables", game.environment.map(({ name }) => `## \`${name}\` {#${name}}`)],
      ["game/bridge-reads", game.reads.map(({ name }) => `## \`${name}\` {#${name}}`)],
      ["game/scripting/functions", game.script.simulation.functions.map(({ name }) => `## \`${name}\` {#${name}}`)],
      ["game/scripting/events", game.script.simulation.events.map(({ name }) => `## \`${name}\` {#${name}}`)],
      ["game/scripting/objects", game.script.simulation.object_types.map(({ name }) => `### \`${name}\` {#${name}}`)],
      ["game/scripting/objects", game.script.simulation.constants.map(({ name }) => `### \`${name}\` {#${name}}`)],
    ];

    for (const [path, headings] of names) {
      expect(headings).not.toEqual([]);
      expect(listEntries(path)).toEqual(expect.arrayContaining(headings));
    }

    for (const { name } of game.definitions) {
      expect(read(`game/definitions/${name}`)).toContain(`[${name}.my_${name}]\n`);
    }
  });

  it("explains once an option that several verbs share, and on each page one that differs", () => {
    function find(heading: string): Array<string> {
      return pages
        .filter(({ content, path }) => path.startsWith("game/command-line/") && content.includes(heading))
        .map(({ path }) => path);
    }

    expect(find("# `--root <ROOT>` {#root}\n")).toEqual(["game/command-line/shared-options"]);
    expect(find("# `--paused` {#paused}\n")).toEqual([
      "game/command-line/start",
      "game/command-line/load",
      "game/command-line/replay",
    ]);
  });

  it("names console arguments as a line writes them, in its order", () => {
    function list(page: string, command: string): Array<string> {
      const headings: Array<string> = listEntries(`game/console/${page}`);
      const start: number = headings.findIndex((heading) => heading.startsWith(`## \`${command}\``)) + 1;
      const length: number = headings.slice(start).findIndex((heading) => heading.startsWith("## "));

      return headings.slice(start, length < 0 ? undefined : start + length);
    }

    expect(list("general", "bind")).toEqual([
      "### `<action>` {#bind.action}",
      "### `<key>` {#bind.key}",
      "### `second` {#bind.second}",
    ]);
    expect(list("general", "pause")).toEqual(["### `on|off` {#pause.switch}"]);
    expect(list("camera", "camera pose").slice(0, 2)).toEqual([
      "### `<position>` {#camera-pose.position}",
      "### `<target>` {#camera-pose.target}",
    ]);
  });
});
