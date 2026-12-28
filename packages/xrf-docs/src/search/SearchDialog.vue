<script setup lang="ts">
import { useData, useRouter } from "vitepress";
import { nextTick, onMounted, ref, useTemplateRef, watch } from "vue";

import { type ISearchResult, loadPagefind } from "#/search/search-client";
import { useSearch } from "#/search/use-search";

const emit = defineEmits<{ close: [] }>();

const { site } = useData();
const router = useRouter();
const { isPending, query, results, status } = useSearch(() => loadPagefind(site.value.base));

const dialog = useTemplateRef<HTMLDialogElement>("dialog");
const active = ref(0);

const failure: string = import.meta.env.DEV
  ? "Search is available only in the built site."
  : "Search could not be loaded. Reload the page to try again.";

onMounted(() => dialog.value?.showModal());

watch(results, () => {
  active.value = 0;
});

async function moveActive(step: number): Promise<void> {
  const count: number = results.value.length;

  if (count) {
    active.value = (active.value + step + count) % count;
    await nextTick();
    dialog.value?.querySelector("[aria-selected='true']")?.scrollIntoView({ block: "nearest" });
  }
}

function open(result: ISearchResult): void {
  dialog.value?.close();
  void router.go(result.url);
}

function openActive(): void {
  // Until the search ends, the list still answers the query before.
  if (!isPending.value && results.value.length) {
    open(results.value[active.value]);
  }
}
</script>

<template>
  <!-- The dialog has no padding, so a click on the element itself is a click on its backdrop. -->
  <dialog ref="dialog" class="search-dialog" aria-label="Search" @close="emit('close')" @click.self="dialog?.close()">
    <div class="search-body">
      <input
        v-model="query"
        class="search-input"
        type="text"
        role="combobox"
        placeholder="Search the documentation"
        aria-label="Search"
        aria-autocomplete="list"
        aria-controls="search-results"
        autocomplete="off"
        spellcheck="false"
        autofocus
        :aria-expanded="results.length > 0"
        :aria-activedescendant="results.length ? `search-result-${active}` : undefined"
        @keydown.down.prevent="moveActive(1)"
        @keydown.up.prevent="moveActive(-1)"
        @keydown.enter.prevent="openActive"
      />
      <div id="search-results" class="search-results" role="listbox" aria-label="Results">
        <a
          v-for="(result, index) in results"
          :id="`search-result-${index}`"
          :key="result.url"
          class="search-result"
          role="option"
          tabindex="-1"
          :href="result.url"
          :aria-selected="index === active"
          @mousemove="active = index"
          @click.exact.prevent="open(result)"
        >
          <span class="search-trail">{{ result.trail }}</span>
          <span class="search-title">{{ result.title }}</span>
          <span class="search-text">{{ result.text }}</span>
        </a>
      </div>
      <p v-if="status === 'failed'" class="search-message" role="status">
        {{ failure }}
      </p>
      <p v-else-if="status === 'ready' && !results.length" class="search-message" role="status">
        No results. Check the spelling or try a shorter word.
      </p>
    </div>
  </dialog>
</template>

<style scoped>
.search-dialog {
  width: min(680px, calc(100vw - 32px));
  max-width: none;
  max-height: none;
  margin: 72px auto auto;
  padding: 0;
  border: 1px solid var(--vp-c-divider);
  border-radius: 8px;
  background-color: var(--vp-c-bg-elv);
  color: var(--vp-c-text-1);
  box-shadow: var(--vp-shadow-4);
  /* The navigation bar around the dialog keeps its text on one line. */
  white-space: normal;
}

.search-dialog::backdrop {
  background-color: rgba(0, 0, 0, 0.5);
}

.search-body {
  display: flex;
  flex-direction: column;
  max-height: calc(100vh - 144px);
  padding: 12px;
}

.search-input {
  flex-shrink: 0;
  height: 44px;
  padding: 0 12px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 6px;
  background-color: var(--vp-c-bg);
  font-size: 16px;
}

.search-input:focus {
  border-color: var(--vp-c-brand-1);
}

.search-results {
  overflow-y: auto;
}

.search-result {
  display: block;
  margin-top: 8px;
  padding: 8px 12px;
  border-radius: 6px;
  line-height: 1.5;
}

.search-result[aria-selected="true"] {
  background-color: var(--vp-c-brand-soft);
}

.search-trail {
  display: block;
  color: var(--vp-c-text-2);
  font-size: 12px;
}

.search-title {
  display: block;
  font-weight: 600;
}

.search-text {
  display: block;
  overflow: hidden;
  color: var(--vp-c-text-2);
  font-size: 13px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.search-message {
  margin: 0;
  padding: 16px 12px 4px;
  color: var(--vp-c-text-2);
  font-size: 14px;
}
</style>
