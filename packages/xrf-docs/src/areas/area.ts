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
  sidebar: Array<ISidebarItem>;
}

/**
 * Link of a sidebar, or a group of links that may also list generated pages.
 */
export interface ISidebarItem extends DefaultTheme.SidebarItem {
  items?: Array<ISidebarItem>;
  /** Generated pages to list after `items`. */
  generated?: IGeneratedPages;
}

/**
 * Generated pages that a sidebar lists by their file names.
 */
export interface IGeneratedPages {
  /** Directory of the pages under `generated/`, which is also their address. */
  directory: string;
  /** Pages directly in it to leave out, such as one that the sidebar links under a title. */
  omit?: Array<string>;
}
