import type { Theme } from "vitepress";
import DefaultTheme from "vitepress/theme";

import SiteLayout from "./SiteLayout.vue";

import "./colors.css";
import "./home.css";

const theme: Theme = {
  extends: DefaultTheme,
  Layout: SiteLayout,
};

export default theme;
