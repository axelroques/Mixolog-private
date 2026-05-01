<script lang="ts">
  import type { Library } from "$lib/types";

  export let libraries: Library[] = [];
  export let activeId: number | null = null;
  export let onSelect: (id: number) => void;
  export let onCreate: (name: string) => void;
  export let onRename: (id: number, name: string) => void;
  export let onDelete: (id: number) => void;

  let adding = false;
  let newName = "";
  let openMenuId: number | null = null;
  let renamingId: number | null = null;
  let renameValue = "";

  function focusOnMount(node: HTMLElement) {
    node.focus();
  }

  function submit() {
    const n = newName.trim();
    if (n) { onCreate(n); newName = ""; adding = false; }
  }
</script>

<aside class="w-[200px] min-w-[200px] h-full bg-bg-2 border-r border-border flex flex-col overflow-hidden">

  <nav class="py-3 flex-1 overflow-y-auto">
    <p class="text-2xs font-semibold tracking-widest uppercase text-text-3 px-4 pb-1.5">Libraries</p>

    {#each libraries as lib (lib.id)}
      <div class="relative w-full">
        {#if renamingId === lib.id}
          <form class="flex items-center gap-1 px-3 py-1" 
            on:submit|preventDefault={() => {
              if (renameValue.trim()) onRename(lib.id, renameValue.trim());
              renamingId = null;
            }}
            >
            <input
              class="flex-1 px-2 py-1 bg-bg-1 border border-accent rounded text-text-1 text-sm outline-none"
              bind:value={renameValue}
              use:focusOnMount
            />
            <button type="submit" class="bg-transparent border-none text-accent cursor-pointer text-sm px-1">✓</button>
            <button type="button" class="bg-transparent border-none text-text-3 cursor-pointer text-sm px-1"
              on:click={() => (renamingId = null)}>×</button>
          </form>
        {:else}
          <div
            class="w-full flex items-center gap-2 px-4 py-[7px] cursor-pointer text-base text-left transition-colors duration-100
              {lib.id === activeId ? 'bg-accent-dim text-accent' : 'text-text-2 hover:bg-bg-3'}"
            role="button"
            tabindex="0"
            on:click={() => onSelect(lib.id)}
            on:keydown={(e) => e.key === 'Enter' && onSelect(lib.id)}
          >
            <span class="text-xs opacity-60">◈</span>
            <span class="flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-sm">{lib.name}</span>
            <span class="text-2xs tabular-nums {lib.id === activeId ? 'text-accent' : 'text-text-3'}">{lib.track_count}</span>
            <button
              title="Library options"
              class="bg-transparent border-none cursor-pointer text-text-3 hover:text-text-1 p-0.5 rounded transition-colors"
              on:click|stopPropagation={() => openMenuId = openMenuId === lib.id ? null : lib.id}
            > 
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="w-4 h-4">
                <path stroke-linecap="round" stroke-linejoin="round" d="M6.75 12a.75.75 0 1 1-1.5 0 .75.75 0 0 1 1.5 0ZM12.75 12a.75.75 0 1 1-1.5 0 .75.75 0 0 1 1.5 0ZM18.75 12a.75.75 0 1 1-1.5 0 .75.75 0 0 1 1.5 0Z" />
              </svg>
            </button>
          </div>

          {#if openMenuId === lib.id}
            <div
              role="menu"
              tabindex="0"
              class="absolute right-2 top-8 z-50 bg-bg-3 border border-border rounded-lg shadow-lg py-1 min-w-[130px]"
              on:mouseleave={() => (openMenuId = null)}
            >
              <button
                class="w-full flex items-center gap-2 px-3 py-2 text-sm text-text-2 hover:bg-bg-2 hover:text-text-1 bg-transparent border-none cursor-pointer text-left transition-colors"
                on:click={() => { renameValue = lib.name; renamingId = lib.id; openMenuId = null; }}
              > 
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="w-4 h-4">
                  <path stroke-linecap="round" stroke-linejoin="round" d="m16.862 4.487 1.687-1.688a1.875 1.875 0 1 1 2.652 2.652L10.582 16.07a4.5 4.5 0 0 1-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 0 1 1.13-1.897l8.932-8.931Zm0 0L19.5 7.125M18 14v4.75A2.25 2.25 0 0 1 15.75 21H5.25A2.25 2.25 0 0 1 3 18.75V8.25A2.25 2.25 0 0 1 5.25 6H10" />
                </svg>
                Rename
              </button>
              <button
                class="w-full flex items-center gap-2 px-3 py-2 text-sm text-red hover:bg-bg-2 bg-transparent border-none cursor-pointer text-left transition-colors"
                on:click={() => { onDelete(lib.id); openMenuId = null; }}
              >
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="w-4 h-4">
                  <path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0" />
                </svg>
                Delete
              </button>
            </div>
          {/if}
        {/if}
      </div>
    {/each}

    {#if adding}
      <form class="flex items-center gap-1 px-3 pt-1.5" on:submit|preventDefault={submit}>
        <input
          class="flex-1 px-2 py-1 bg-bg-1 border border-accent rounded text-text-1 text-sm outline-none"
          bind:value={newName}
          placeholder="Library name…"
          use:focusOnMount
        />
        <button type="submit" class="bg-transparent border-none text-accent cursor-pointer text-sm px-1">✓</button>
        <button type="button" class="bg-transparent border-none text-text-3 cursor-pointer text-sm px-1"
          on:click={() => { adding = false; newName = ""; }}>×</button>
      </form>
    {:else}
      <button
        class="w-[calc(100%-24px)] mx-3 mt-1.5 py-[7px] bg-transparent border border-dashed border-border rounded-md text-text-3 text-sm cursor-pointer transition-colors duration-100 hover:border-accent hover:text-accent"
        on:click={() => (adding = true)}
      >
        + New library
      </button>
    {/if}
  </nav>
</aside>