<script lang="ts">
  import { createQuery } from "@tanstack/svelte-query";
  import { invoke } from "@tauri-apps/api/core";

  type PackageSummary = {
    name: string;
    version: string;
  };

  const ROW_HEIGHT = 32;
  const OVERSCAN = 8;

  let viewport: HTMLDivElement | undefined = $state();
  let scrollTop = $state(0);
  let viewportHeight = $state(480);

  const packages = createQuery(() => ({
    queryKey: ["packages"],
    queryFn: () => invoke<PackageSummary[]>("list_packages"),
  }));

  let rows = $derived(packages.data ?? []);
  let start = $derived(Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN));
  let visibleCount = $derived(Math.ceil(viewportHeight / ROW_HEIGHT) + OVERSCAN * 2);
  let end = $derived(Math.min(rows.length, start + visibleCount));
  let visible = $derived(rows.slice(start, end));
  let offset = $derived(start * ROW_HEIGHT);
  let totalHeight = $derived(rows.length * ROW_HEIGHT);

  function onScroll(event: Event) {
    const target = event.currentTarget as HTMLDivElement;
    scrollTop = target.scrollTop;
    viewportHeight = target.clientHeight;
  }

  $effect(() => {
    if (viewport) {
      viewportHeight = viewport.clientHeight;
    }
  });
</script>

<div class="flex h-screen flex-col bg-white text-slate-900">
  <header class="border-b border-slate-200 px-4 py-3">
    <h1 class="text-lg font-semibold">Synaptic</h1>
    {#if packages.isPending}
      <p class="text-sm text-slate-600">Loading packages…</p>
    {:else if packages.isError}
      <p class="text-sm text-red-700">{packages.error.message}</p>
    {:else if rows.length === 0}
      <p class="text-sm text-slate-600">No packages in the cache.</p>
    {:else}
      <p class="text-sm text-slate-600">{rows.length} packages</p>
    {/if}
  </header>

  {#if packages.isSuccess && rows.length > 0}
    <div class="grid grid-cols-[1fr_16rem] border-b border-slate-200 bg-slate-50 px-4 py-2 text-sm font-medium" role="row">
      <span role="columnheader">Name</span>
      <span role="columnheader">Version</span>
    </div>
    <div
      bind:this={viewport}
      class="min-h-0 flex-1 overflow-auto"
      onscroll={onScroll}
      role="table"
      aria-label="Packages"
    >
      <div style="height: {totalHeight}px; position: relative;">
        <div style="transform: translateY({offset}px);">
          {#each visible as row, index (start + index)}
            <div
              class="grid grid-cols-[1fr_16rem] border-b border-slate-100 px-4 text-sm"
              style="height: {ROW_HEIGHT}px; line-height: {ROW_HEIGHT}px;"
              role="row"
            >
              <span class="truncate" role="cell">{row.name}</span>
              <span class="truncate font-mono" role="cell">{row.version}</span>
            </div>
          {/each}
        </div>
      </div>
    </div>
  {/if}
</div>
