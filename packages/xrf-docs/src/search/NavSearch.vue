<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";

import SearchDialog from "./SearchDialog.vue";

const isOpen = ref(false);

function onKeydown(event: KeyboardEvent): void {
  const isShortcut: boolean = (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k";
  const isSlash: boolean = event.key === "/" && !isTyping(event.target);

  if (isShortcut || isSlash) {
    event.preventDefault();
    isOpen.value = true;
  }
}

function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName))
  );
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <div class="nav-search">
    <button type="button" class="nav-search-button" aria-label="Search" @click="isOpen = true">
      <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
        <path
          d="M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13Zm4.8 11.3L20 20"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
        />
      </svg>
      <span class="nav-search-label">Search</span>
      <kbd class="nav-search-key">Ctrl K</kbd>
    </button>
    <SearchDialog v-if="isOpen" @close="isOpen = false" />
  </div>
</template>

<style scoped>
.nav-search {
  display: flex;
  flex-grow: 1;
  align-items: center;
  justify-content: flex-end;
}

.nav-search-button {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 40px;
  padding: 0 12px;
  color: var(--vp-c-text-2);
  font-size: 13px;
  font-weight: 500;
}

.nav-search-button:hover {
  color: var(--vp-c-text-1);
}

.nav-search-label,
.nav-search-key {
  display: none;
}

.nav-search-key {
  margin-left: auto;
  padding: 0 6px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 4px;
  font-family: var(--vp-font-family-base);
  font-size: 12px;
  line-height: 20px;
}

@media (min-width: 768px) {
  .nav-search {
    justify-content: flex-start;
    padding-left: 24px;
  }

  .nav-search-button {
    width: 220px;
    border: 1px solid transparent;
    border-radius: 8px;
    background-color: var(--vp-c-bg-alt);
  }

  .nav-search-button:hover {
    border-color: var(--vp-c-brand-1);
  }

  .nav-search-label,
  .nav-search-key {
    display: block;
  }
}
</style>
