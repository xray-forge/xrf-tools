<script setup lang="ts">
import { useData } from "vitepress";

import { REPOSITORY_URL } from "#/site/repository";
import type { IThemeConfig } from "#/site/theme-config";

const { theme } = useData<IThemeConfig>();
</script>

<template>
  <footer class="site-revision">
    Revision <a :href="`${REPOSITORY_URL}/commit/${theme.revision.commit}`">{{ theme.revision.commit }}</a>,
    <time :datetime="theme.revision.date">{{ theme.revision.date }}</time>
  </footer>
</template>

<style scoped>
.site-revision {
  padding: 24px;
  text-align: center;
  font-size: 13px;
  color: var(--vp-c-text-2);
}

.site-revision a {
  text-decoration: underline;
  text-underline-offset: 2px;
}

.site-revision a:hover {
  color: var(--vp-c-text-1);
}
</style>
