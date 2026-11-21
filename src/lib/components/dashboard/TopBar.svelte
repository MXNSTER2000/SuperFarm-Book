<script lang="ts">
  /**
   * TopBar Component
   * macOS Window Titlebar with Traffic Lights, Brand Mark, Game Selector, and SurrealDB Status.
   * Uses semantic tokens from app.css for high contrast and readability.
   */
  import {
    CoinsIcon as Coins,
    CaretDownIcon as CaretDown,
    CheckIcon as Check,
    ArrowsClockwiseIcon as RefreshCw,
    SunIcon as Sun,
    MoonIcon as Moon,
  } from "phosphor-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import { theme } from "$lib/theme.svelte.js";
  import type { GameOption } from "$lib/types.js";

  let {
    loading = false,
    selectedGame = $bindable(),
    onRefresh = () => {},
    onAddGame = () => {},
  }: {
    loading?: boolean;
    selectedGame: GameOption;
    onRefresh?: () => void;
    onAddGame?: () => void;
  } = $props();

  let gameDropdownOpen = $state(false);

  const availableGames: GameOption[] = [
    {
      id: "dsr",
      name: "Digimon Super Rumble",
      sub: "DSR · 4 Bots · Bits Currency",
      code: "DSR · Bits",
      initial: "D",
      active: true,
    },
    {
      id: "dmo",
      name: "Digimon Masters Online",
      sub: "DMO · Tera & Mega Currency",
      code: "DMO · Tera",
      initial: "M",
      active: false,
    },
    {
      id: "msw",
      name: "MapleStory Worlds",
      sub: "MSW · Meso Currency",
      code: "MSW · Meso",
      initial: "W",
      active: false,
    },
  ];
</script>

<header
  class="w-full bg-card/90 backdrop-blur-md border-b border-border px-4 sm:px-6 py-2.5 flex items-center justify-between shadow-xs sticky top-0 z-40 select-none"
>
  <!-- Left Cluster: Brand -->
  <div class="flex items-center gap-3 sm:gap-4">
    <div class="flex items-center gap-2.5">
      <div
        class="w-5 h-5 rounded-md bg-primary flex items-center justify-center text-primary-foreground shadow-xs"
      >
        <Coins class="w-3.5 h-3.5" />
      </div>
      <div class="flex items-baseline gap-1.5">
        <span class="text-sm font-bold tracking-tight text-foreground"
          >Super Farm</span
        >
        <span class="text-[11px] text-muted-foreground font-mono">v0.1.0</span>
      </div>
    </div>
  </div>

  <!-- Right Cluster: Game Selector Dropdown (ON THE RIGHT!) + DB Status -->
  <div class="flex items-center gap-3">
    <!-- Game Selector Dropdown (shadcn-svelte DropdownMenu) -->
    <DropdownMenu.Root bind:open={gameDropdownOpen}>
      <DropdownMenu.Trigger
        class="h-8.5 px-2.5 py-1.5 rounded-lg border border-border bg-card hover:bg-muted text-xs font-medium text-foreground flex items-center gap-2 transition-all cursor-pointer shadow-xs focus:outline-none focus:ring-2 focus:ring-ring/40"
      >
        <div
          class="w-5 h-5 rounded bg-primary/10 text-primary border border-primary/20 flex items-center justify-center font-bold text-[10px]"
        >
          {selectedGame.initial}
        </div>
        <span class="font-semibold text-xs tracking-tight text-foreground">
          {selectedGame.name}
        </span>
        <Badge variant="outline" class="h-4.5 px-1.5 text-[10px] font-semibold bg-muted text-muted-foreground border-border rounded">
          {selectedGame.code}
        </Badge>
        <CaretDown
          class={`w-3 h-3 text-muted-foreground transition-transform ${gameDropdownOpen ? "rotate-180" : ""}`}
        />
      </DropdownMenu.Trigger>

      <DropdownMenu.Content class="w-72 p-1.5 space-y-1" align="end" sideOffset={6}>
        <DropdownMenu.Label class="px-2.5 py-1 text-[10px] font-bold text-muted-foreground uppercase tracking-wider">
          Select Active Game
        </DropdownMenu.Label>

        {#each availableGames as game}
          <DropdownMenu.Item
            class={`w-full flex items-center justify-between p-2.5 rounded-lg text-left text-xs transition-colors cursor-pointer ${
              selectedGame.id === game.id
                ? "bg-primary text-primary-foreground shadow-xs font-semibold"
                : "hover:bg-muted text-foreground"
            }`}
            onclick={() => {
              selectedGame = game;
            }}
          >
            <div class="space-y-0.5">
              <div class="font-semibold text-xs flex items-center gap-1.5">
                {game.name}
              </div>
              <div
                class={`text-[10.5px] ${
                  selectedGame.id === game.id
                    ? "text-primary-foreground/80"
                    : "text-muted-foreground"
                }`}
              >
                {game.sub}
              </div>
            </div>
            {#if selectedGame.id === game.id}
              <Check
                class="w-4 h-4 text-primary-foreground font-bold shrink-0"
              />
            {/if}
          </DropdownMenu.Item>
        {/each}

        <DropdownMenu.Separator />

        <DropdownMenu.Item
          class="w-full text-left px-2.5 py-1.5 text-xs font-semibold text-primary hover:bg-primary/10 rounded-lg transition-colors cursor-pointer"
          onclick={onAddGame}
        >
          + Add Supported Game...
        </DropdownMenu.Item>
      </DropdownMenu.Content>
    </DropdownMenu.Root>

    <div class="h-4 w-[1px] bg-border"></div>

    <!-- SurrealDB status badge (shadcn Badge) -->
    <Badge variant="outline" class="h-7 px-2 gap-1.5 text-[11px] font-medium text-muted-foreground border-border bg-card/60">
      <span
        class="w-1.5 h-1.5 rounded-full bg-emerald-500 shadow-[0_0_8px_rgba(52,199,89,0.5)]"
      ></span>
      <span class="hidden sm:inline">SurrealDB · Local</span>
    </Badge>

    <!-- Theme Toggle (Light / Dark Mode) -->
    <Button
      variant="ghost"
      size="icon"
      class="h-7 w-7 rounded-lg text-muted-foreground hover:text-foreground hover:bg-muted cursor-pointer transition-colors"
      onclick={() => theme.toggle()}
      title={theme.isDark ? "Switch to Light Mode" : "Switch to Dark Mode"}
      aria-label="Toggle theme"
    >
      {#if theme.isDark}
        <Sun class="w-3.5 h-3.5 text-amber-400" weight="bold" />
      {:else}
        <Moon class="w-3.5 h-3.5" weight="bold" />
      {/if}
    </Button>

    <Button
      variant="ghost"
      size="icon"
      class="h-7 w-7 rounded-lg text-muted-foreground hover:text-foreground cursor-pointer"
      onclick={onRefresh}
      title="Refresh data"
    >
      <RefreshCw class={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`} />
    </Button>
  </div>
</header>
