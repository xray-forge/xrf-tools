import type { DefaultTheme } from "vitepress";

import type { IRevision } from "#/site/revision";

/**
 * Settings of the default theme, with what this site's own components read.
 */
export interface IThemeConfig extends DefaultTheme.Config {
  revision: IRevision;
}
