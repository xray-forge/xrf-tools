import { defineConfigWithTheme } from "vitepress";

import { AREAS } from "#/areas/areas";
import { REPOSITORY_URL } from "#/site/repository";
import { type IRevision, readRevision } from "#/site/revision";
import type { IThemeConfig } from "#/site/theme-config";

const BASE: string = "/xrf-tools/";

const revision: IRevision = readRevision(import.meta.dirname);

export default defineConfigWithTheme<IThemeConfig>({
  title: "XRF Tools",
  description: "Documentation of the XRF Tools CLI, editor and game for the X-Ray 1.6 engine.",
  lang: "en",
  base: BASE,
  // The deployed address is `/cli/level/build`, with no extension.
  cleanUrls: true,
  srcDir: "pages",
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
    sidebar: Object.fromEntries(AREAS.map(({ id, sidebar }) => [`/${id}/`, sidebar])),
    outline: { level: [2, 3] },
    socialLinks: [{ icon: "github", link: REPOSITORY_URL }],
  },
});
