<script setup lang="ts">
import { useData } from "vitepress";
import DefaultTheme from "vitepress/theme";

import NavSearch from "#/search/NavSearch.vue";

import SiteRevision from "./SiteRevision.vue";

const { frontmatter } = useData();
</script>

<template>
  <DefaultTheme.Layout>
    <template #nav-bar-content-before>
      <NavSearch />
    </template>
    <template #doc-after>
      <SiteRevision />
    </template>
    <template #layout-bottom>
      <SiteRevision v-if="frontmatter.layout === 'home'" />
    </template>
  </DefaultTheme.Layout>
</template>
