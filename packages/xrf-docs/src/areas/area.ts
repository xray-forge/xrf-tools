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
 * Link of a sidebar, or a group of links that may also list pages of the reference.
 */
export interface ISidebarItem extends DefaultTheme.SidebarItem {
  items?: Array<ISidebarItem>;
  /** Pages of the reference to list after `items`. */
  reference?: IReferencePages;
}

/**
 * Pages of the reference that a sidebar lists by the last word of their addresses.
 */
export interface IReferencePages {
  /** Address that the pages start with, without a slash at either end. */
  directory: string;
  /** Pages directly in it to leave out, such as one that the sidebar links under a title. */
  omit?: Array<string>;
}
