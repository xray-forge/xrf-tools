import type { DefaultTheme } from "vitepress";

/**
 * One part of the site, with its own entry in the top bar.
 */
export interface IArea {
  /** First segment of the address of every page in the area. */
  id: string;
  /** Name in the top bar and in search results. */
  title: string;
  /** Groups of links beside every page of the area. */
  sidebar: Array<DefaultTheme.SidebarItem>;
  /** Title of the generated reference below those groups, for an area that has one. */
  reference?: string;
}
