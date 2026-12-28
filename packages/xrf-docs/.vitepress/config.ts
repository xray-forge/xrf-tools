import { resolve } from "node:path";

import { type DefaultTheme, defineConfigWithTheme } from "vitepress";

import type { IArea } from "#/areas/area";
import { AREAS } from "#/areas/areas";
import { readReferenceSidebar } from "#/areas/reference-sidebar";
import { REPOSITORY_URL } from "#/site/repository";
import { type IRevision, readRevision } from "#/site/revision";
import type { IThemeConfig } from "#/site/theme-config";

const BASE: string = "/xrf-tools/";

const GENERATED: string = resolve(import.meta.dirname, "../generated");

const revision: IRevision = readRevision(import.meta.dirname);

export default defineConfigWithTheme<IThemeConfig>({
  title: "XRF Tools",
  description: "Documentation of the XRF Tools CLI, editor and game for the X-Ray 1.6 engine.",
  lang: "en",
  base: BASE,
  // The deployed address is `/cli/level/build`, with no extension.
  cleanUrls: true,
  // Written and generated pages share one address space: `generated/cli/level/build.md` is `/cli/level/build`.
  srcDir: ".",
  srcExclude: ["target/**", "generated/cli/command-groups.md"],
  rewrites: { "pages/:path(.*)": ":path", "generated/:path(.*)": ":path" },
  outDir: "target/dist",
  cacheDir: "target/vitepress-cache",
  head: [["link", { rel: "icon", type: "image/svg+xml", href: `${BASE}brand/xrf-mark-disc.svg` }]],
  markdown: {
    languageAlias: { ltx: "ini" },
  },
  themeConfig: {
    revision,
    logo: "/brand/xrf-mark-disc.svg",
    nav: AREAS.map(({ id, title }) => ({ text: title, link: `/${id}/`, activeMatch: `^/${id}/` })),
    sidebar: Object.fromEntries(AREAS.map((area) => [`/${area.id}/`, createSidebar(area)])),
    outline: { level: [2, 3] },
    notFound: {
      title: "Page not found",
      quote: "The page may have been moved or removed. Search, or start from the home page.",
      linkText: "Home page",
      linkLabel: "Go to the home page",
    },
    socialLinks: [{ icon: "github", link: REPOSITORY_URL }],
  },
});

/**
 * Returns the links beside every page of an area, its generated reference last.
 */
function createSidebar({ id, reference, sidebar }: IArea): Array<DefaultTheme.SidebarItem> {
  return reference
    ? [...sidebar, { text: reference, items: readReferenceSidebar(resolve(GENERATED, id), `/${id}/`) }]
    : sidebar;
}
