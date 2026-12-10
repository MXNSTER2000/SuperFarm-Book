<script lang="ts">
  /**
   * TopBar Component
   * macOS Window Titlebar with Brand Mark, Game Selector, SurrealDB Status, Language Switcher, and Theme Toggle.
   * Uses semantic tokens from app.css for high contrast and readability.
   */
  import {
    CoinsIcon as Coins,
    ArrowsClockwiseIcon as RefreshCw,
    SunIcon as Sun,
    MoonIcon as Moon,
    TranslateIcon as Translate,
    MagnifyingGlassPlusIcon as MagnifyingGlassPlus,
    FloppyDisk,
    UserSwitch,
  } from "phosphor-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Select from "$lib/components/ui/select/index.js";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { theme } from "$lib/theme.svelte.js";
  import { scale, SCALE_PRESETS } from "$lib/scale.svelte.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
  import type { GameOption, ProfileEntry } from "$lib/types.js";

  let {
    loading = false,
    selectedGame = $bindable(),
    profiles = [],
    activeProfileId = "default",
    onSwitchProfile = () => {},
    onOpenProfiles = () => {},
    onRefresh = () => {},
    onAddGame = () => {},
    onSelectComingSoon = () => {},
    onOpenBackup = () => {},
  }: {
    loading?: boolean;
    selectedGame: GameOption;
    profiles?: ProfileEntry[];
    activeProfileId?: string;
    onSwitchProfile?: (profileId: string) => void;
    onOpenProfiles?: () => void;
    onRefresh?: () => void;
    onAddGame?: () => void;
    onSelectComingSoon?: (game: GameOption) => void;
    onOpenBackup?: () => void;
  } = $props();

  let activeProfile = $derived(
    profiles.find((p) => p.id === activeProfileId) ?? profiles[0],
  );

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

  function handleSelectGame(val: string) {
    if (val === selectedGame.id) return;
    const found = availableGames.find((g) => g.id === val);
    if (!found) return;

    if (!found.active || found.id !== "dsr") {
      onSelectComingSoon(found);
      return;
    }
    selectedGame = found;
  }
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
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <span {...props} class="text-[11px] text-muted-foreground font-mono cursor-default hover:text-foreground transition-colors">v1.2.1</span>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content side="bottom" class="text-xs">
            {t('topbar.versionTooltip')}
          </Tooltip.Content>
        </Tooltip.Root>
      </div>
    </div>

    <div class="h-4 w-[1px] bg-border hidden sm:block"></div>

    <!-- Save Profile Switcher Dropdown -->
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <div {...props}>
            <Select.Root
              value={activeProfileId}
              onValueChange={(val: string) => {
                if (val && val !== activeProfileId) {
                  onSwitchProfile(val);
                }
              }}
            >
              <Select.Trigger
                class="h-8 w-auto max-w-[190px] px-2.5 py-1 rounded-lg border-border bg-card hover:bg-muted text-xs font-medium text-foreground flex items-center gap-1.5 transition-all cursor-pointer shadow-xs focus:ring-ring/40"
              >
                <UserSwitch class="w-3.5 h-3.5 text-primary shrink-0" weight="duotone" />
                <span class="truncate font-semibold text-xs">
                  {activeProfile?.name ?? "Default"}
                </span>
              </Select.Trigger>

              <Select.Content class="w-64 p-1.5 space-y-1" align="start" sideOffset={6}>
                <div
                  class="px-2.5 py-1 text-[10px] font-bold text-muted-foreground uppercase tracking-wider"
                >
                  {t('topbar.selectProfile')}
                </div>

                {#each profiles as profile (profile.id)}
                  <Select.Item
                    value={profile.id}
                    label={profile.name}
                    class="p-2 rounded-lg text-xs cursor-pointer"
                  >
                    <div class="flex flex-col gap-0.5 min-w-0">
                      <span class="font-semibold text-xs text-foreground truncate">
                        {profile.name}
                      </span>
                      {#if profile.notes}
                        <span class="text-[10.5px] text-muted-foreground truncate">
                          {profile.notes}
                        </span>
                      {/if}
                    </div>
                  </Select.Item>
                {/each}

                <div class="my-1 border-t border-border"></div>

                <button
                  type="button"
                  class="w-full text-left px-2.5 py-1.5 text-xs font-semibold text-primary hover:bg-primary/10 rounded-lg transition-colors cursor-pointer"
                  onclick={onOpenProfiles}
                >
                  {t('topbar.manageProfiles')}
                </button>
              </Select.Content>
            </Select.Root>
          </div>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content side="bottom" class="text-xs">
        {t('topbar.profileTooltip', { name: activeProfile?.name ?? 'Default' })}
      </Tooltip.Content>
    </Tooltip.Root>
  </div>

  <!-- Right Cluster: Game Selector Dropdown + DB Status + Language Switcher + Theme Toggle + Refresh -->
  <div class="flex items-center gap-2.5 sm:gap-3">
    <!-- Game Selector Dropdown -->
    <Select.Root
      value={selectedGame.id}
      onValueChange={handleSelectGame}
    >
      <Select.Trigger
        class="h-8.5 w-auto px-2.5 py-1.5 rounded-lg border-border bg-card hover:bg-muted text-xs font-medium text-foreground flex items-center gap-2 transition-all cursor-pointer shadow-xs focus:ring-ring/40"
      >
        <div class="flex items-center gap-2">
          <div
            class="w-5 h-5 rounded bg-primary/10 text-primary border border-primary/20 flex items-center justify-center font-bold text-[10px]"
          >
            {selectedGame.initial}
          </div>
          <span class="font-semibold text-xs tracking-tight text-foreground">
            {selectedGame.name}
          </span>
          <Badge
            variant="outline"
            class="h-4.5 px-1.5 text-[10px] font-semibold bg-muted text-muted-foreground border-border rounded"
          >
            {selectedGame.code}
          </Badge>
        </div>
      </Select.Trigger>

      <Select.Content class="w-72 p-1.5 space-y-1" align="end" sideOffset={6}>
        <div
          class="px-2.5 py-1 text-[10px] font-bold text-muted-foreground uppercase tracking-wider"
        >
          {t('topbar.selectGame')}
        </div>

        {#each availableGames as game}
          <Select.Item
            value={game.id}
            label={game.name}
            class="p-2.5 rounded-lg text-xs cursor-pointer"
          >
            <div class="flex items-center justify-between w-full gap-2">
              <div class="space-y-0.5">
                <div class="font-semibold text-xs flex items-center gap-1.5 text-foreground">
                  {game.name}
                </div>
                <div class="text-[10.5px] text-muted-foreground">
                  {game.sub}
                </div>
              </div>
              {#if !game.active}
                <Badge
                  variant="outline"
                  class="h-4.5 px-1.5 text-[9px] font-semibold text-amber-600 dark:text-amber-400 border-amber-500/20 bg-amber-500/10 rounded shrink-0"
                >
                  {t('topbar.comingSoonBadge')}
                </Badge>
              {/if}
            </div>
          </Select.Item>
        {/each}

        <div class="my-1 border-t border-border"></div>

        <button
          type="button"
          class="w-full text-left px-2.5 py-1.5 text-xs font-semibold text-primary hover:bg-primary/10 rounded-lg transition-colors cursor-pointer"
          onclick={onAddGame}
        >
          {t('topbar.addGame')}
        </button>
      </Select.Content>
    </Select.Root>

    <div class="h-4 w-[1px] bg-border"></div>

    <!-- SurrealDB status badge -->
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <div {...props}>
            <Badge variant="outline" class="h-7 px-2 gap-1.5 text-[11px] font-medium text-muted-foreground border-border bg-card/60 cursor-default">
              <span
                class="w-1.5 h-1.5 rounded-full bg-emerald-500 shadow-[0_0_8px_rgba(52,199,89,0.5)]"
              ></span>
              <span class="hidden sm:inline">{t('topbar.dbStatus')}</span>
            </Badge>
          </div>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content side="bottom" class="text-xs">
        <p class="font-semibold text-foreground">{t('topbar.dbTooltipTitle')}</p>
        <p class="text-[10.5px] text-muted-foreground">{t('topbar.dbTooltipDesc')}</p>
      </Tooltip.Content>
    </Tooltip.Root>

    <!-- UI Scale Selector Dropdown -->
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <div {...props}>
            <Select.Root
              value={String(scale.scale)}
              onValueChange={(val: string) => {
                if (val) scale.setScale(Number(val));
              }}
            >
              <Select.Trigger
                class="h-7 w-auto px-2 py-1 rounded-lg border-border bg-card/60 hover:bg-muted text-[11px] font-mono font-semibold text-muted-foreground hover:text-foreground flex items-center gap-1.5 transition-all cursor-pointer shadow-xs focus:ring-ring/40"
              >
                <MagnifyingGlassPlus class="w-3.5 h-3.5 text-primary" weight="bold" />
                <span>{scale.scale}%</span>
              </Select.Trigger>
              <Select.Content class="w-32 p-1" align="end" sideOffset={6}>
                {#each SCALE_PRESETS as preset}
                  <Select.Item
                    value={String(preset)}
                    label={`${preset}%`}
                    class="px-2.5 py-1.5 text-xs font-mono cursor-pointer flex justify-between items-center"
                  >
                    <span>{preset}%</span>
                    {#if preset === 100}
                      <span class="text-[9px] text-muted-foreground uppercase font-sans">def</span>
                    {/if}
                  </Select.Item>
                {/each}
              </Select.Content>
            </Select.Root>
          </div>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content side="bottom" class="text-xs">
        {t('topbar.scaleTooltip')}
      </Tooltip.Content>
    </Tooltip.Root>

    <!-- Language Switcher (Indonesian / English Toggle) -->
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <Button
            {...props}
            variant="ghost"
            size="sm"
            class="h-7 px-2 rounded-lg text-muted-foreground hover:text-foreground hover:bg-muted cursor-pointer transition-colors flex items-center gap-1 font-semibold text-xs"
            onclick={() => i18n.toggleLocale()}
            aria-label="Switch Language"
          >
            <Translate class="w-3.5 h-3.5 text-primary" weight="bold" />
            <span class="text-[11px] font-bold tracking-wider">{i18n.current.toUpperCase()}</span>
          </Button>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content side="bottom" class="text-xs">
        {t('topbar.languageTooltip')}
      </Tooltip.Content>
    </Tooltip.Root>

    <!-- Theme Toggle (Light / Dark Mode) -->
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <Button
            {...props}
            variant="ghost"
            size="icon"
            class="h-7 w-7 rounded-lg text-muted-foreground hover:text-foreground hover:bg-muted cursor-pointer transition-colors"
            onclick={() => theme.toggle()}
            aria-label="Toggle theme"
          >
            {#if theme.isDark}
              <Sun class="w-3.5 h-3.5 text-amber-400" weight="bold" />
            {:else}
              <Moon class="w-3.5 h-3.5" weight="bold" />
            {/if}
          </Button>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content side="bottom">
        {theme.isDark ? t('topbar.themeToLight') : t('topbar.themeToDark')}
      </Tooltip.Content>
    </Tooltip.Root>

    <!-- Refresh Button -->
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <Button
            {...props}
            variant="ghost"
            size="icon"
            class="h-7 w-7 rounded-lg text-muted-foreground hover:text-foreground cursor-pointer"
            onclick={onRefresh}
            aria-label="Refresh data"
          >
            <RefreshCw class={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`} />
          </Button>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content side="bottom">
        {t('topbar.refreshTooltip')}
      </Tooltip.Content>
    </Tooltip.Root>

    <!-- Backup & Restore JSON Dialog Button -->
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <Button
            {...props}
            variant="ghost"
            size="sm"
            class="h-7 px-2 rounded-lg text-muted-foreground hover:text-foreground hover:bg-muted cursor-pointer transition-colors flex items-center gap-1 text-xs font-medium"
            onclick={onOpenBackup}
            aria-label="Backup and Restore JSON"
          >
            <FloppyDisk class="w-3.5 h-3.5 text-primary" weight="bold" />
            <span class="hidden sm:inline text-[11px]">{t('topbar.backupBtn')}</span>
          </Button>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content side="bottom">
        {t('topbar.backupTooltip')}
      </Tooltip.Content>
    </Tooltip.Root>
  </div>
</header>
