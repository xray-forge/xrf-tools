import { resolve } from "node:path";

import { defineConfigWithTheme } from "vitepress";

import { AREAS } from "#/areas/areas";
import { createSidebar } from "#/areas/reference-sidebar";
import type { IReferencePage } from "#/reference/reference-page";
import { listReferencePages } from "#/reference/reference-pages";
import { createWrittenPagePlugin } from "#/reference/written-page";
import { REPOSITORY_URL } from "#/site/repository";
import { type IRevision, readRevision } from "#/site/revision";
import type { IThemeConfig } from "#/site/theme-config";

const BASE: string = "/xrf-tools/";

const ROOT: string = resolve(import.meta.dirname, "..");

const reference: Array<IReferencePage> = listReferencePages(ROOT);

const REFERENCE_PATHS: Array<string> = reference.map(({ path }) => path);

const revision: IRevision = readRevision(ROOT);

export default defineConfigWithTheme<IThemeConfig>({
  title: "XRF Tools",
  description: "Documentation of the XRF Tools CLI, editor and game for the X-Ray 1.6 engine.",
  lang: "en",
  base: BASE,
  // The deployed address is `/cli/xray-level/build`, with no extension.
  cleanUrls: true,
  // The pages written by hand and those of the reference share one address space.
  srcDir: ".",
  srcExclude: ["target/**"],
  rewrites: { "pages/:path(.*)": ":path", "reference/:path(.*)": ":path" },
  outDir: "target/dist",
  cacheDir: "target/vitepress-cache",
  head: [["link", { rel: "icon", type: "image/svg+xml", href: `${BASE}brand/xrf-mark-disc.svg` }]],
  markdown: {
    languageAlias: { ltx: "ini" },
  },
  vite: { plugins: [createWrittenPagePlugin(ROOT, reference)] },
  themeConfig: {
    revision,
    logo: "/brand/xrf-mark-disc.svg",
    nav: AREAS.map(({ id, title }) => ({ text: title, link: `/${id}/`, activeMatch: `^/${id}/` })),
    sidebar: Object.fromEntries(AREAS.map(({ id, sidebar }) => [`/${id}/`, createSidebar(sidebar, REFERENCE_PATHS)])),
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
