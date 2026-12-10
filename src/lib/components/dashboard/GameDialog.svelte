<script lang="ts">
  /**
   * GameDialog Component
   * Manage multi-game presets and custom games: switch active game, configure currency
   * name/list, unit scaling (x1, K, M, B), and default IDR rate, or create/delete custom games.
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import {
    GameController,
    PlusIcon as Plus,
    PencilSimpleIcon as Pencil,
    TrashIcon as Trash2,
    CheckIcon as Check,
  } from "phosphor-svelte";
  import { formatIdr, formatNumberDots, parseDotsToNumber } from "$lib/formatters.js";
  import { t } from "$lib/i18n/index.svelte.js";
  import type {
    GameOption,
    CreateGameInput,
    UpdateGameInput,
  } from "$lib/types.js";

  type ScaleKey = "x1" | "1K" | "1M" | "1B";

  const SCALE_OPTIONS: Array<{
    key: ScaleKey;
    unitLabel: string;
    unitDivisor: number;
    rateUnitLabel: string;
    labelKey: "game.scaleUnit" | "game.scaleThousand" | "game.scaleMillion" | "game.scaleBillion";
  }> = [
    { key: "x1", unitLabel: "", unitDivisor: 1, rateUnitLabel: "1", labelKey: "game.scaleUnit" },
    { key: "1K", unitLabel: "K", unitDivisor: 1_000, rateUnitLabel: "1K", labelKey: "game.scaleThousand" },
    { key: "1M", unitLabel: "M", unitDivisor: 1_000_000, rateUnitLabel: "1M", labelKey: "game.scaleMillion" },
    { key: "1B", unitLabel: "B", unitDivisor: 1_000_000_000, rateUnitLabel: "1B", labelKey: "game.scaleBillion" },
  ];

  function detectScaleKey(divisor?: number): ScaleKey {
    if (!divisor || divisor === 1_000_000) return "1M";
    if (divisor >= 1_000_000_000) return "1B";
    if (divisor >= 1_000) return "1K";
    return "x1";
  }

  let {
    open = $bindable(false),
    games = [],
    activeGameId = "dsr",
    busy = false,
    onSwitch = async (_id: string) => {},
    onCreate = async (_input: CreateGameInput) => true,
    onUpdate = async (_input: UpdateGameInput) => true,
    onRequestDelete = (_game: GameOption) => {},
  }: {
    open: boolean;
    games: GameOption[];
    activeGameId: string;
    busy?: boolean;
    onSwitch: (gameId: string) => Promise<void> | void;
    onCreate: (input: CreateGameInput) => Promise<boolean>;
    onUpdate: (input: UpdateGameInput) => Promise<boolean>;
    onRequestDelete: (game: GameOption) => void;
  } = $props();

  // Create form state
  let newName = $state("");
  let newCode = $state("");
  let newCurrency = $state("Gold");
  let newExtraCurrencies = $state("");
  let newScaleKey = $state<ScaleKey>("1M");
  let newDefaultRate = $state(5000);
  let newDefaultRateStr = $state(formatNumberDots(5000));

  // Inline Edit state
  let editingId = $state<string | null>(null);
  let editName = $state("");
  let editCode = $state("");
  let editCurrency = $state("");
  let editExtraCurrencies = $state("");
  let editScaleKey = $state<ScaleKey>("1M");
  let editDefaultRate = $state(5000);
  let editDefaultRateStr = $state("");

  function startEdit(game: GameOption) {
    editingId = game.id;
    editName = game.name;
    editCode = game.code;
    editCurrency = game.currency_name || "Bits";
    editExtraCurrencies = (game.available_currencies ?? []).join(", ");
    editScaleKey = detectScaleKey(game.unit_divisor);
    editDefaultRate = game.default_rate ?? 5000;
    editDefaultRateStr = formatNumberDots(editDefaultRate);
  }

  function cancelEdit() {
    editingId = null;
  }

  function parseCurrencyList(primary: string, raw: string): string[] {
    const items = raw
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const list: string[] = [];
    if (primary.trim()) list.push(primary.trim());
    for (const item of items) {
      if (!list.some((existing) => existing.toLowerCase() === item.toLowerCase())) {
        list.push(item);
      }
    }
    return list;
  }

  function handleRateText(raw: string, isEdit: boolean) {
    const parsed = parseDotsToNumber(raw);
    const formatted = parsed > 0 ? formatNumberDots(parsed) : "";
    if (isEdit) {
      editDefaultRate = parsed;
      editDefaultRateStr = formatted;
    } else {
      newDefaultRate = parsed;
      newDefaultRateStr = formatted;
    }
  }

  async function submitEdit() {
    if (!editingId || !editName.trim() || !editCurrency.trim() || busy) return;
    const original = games.find((g) => g.id === editingId);
    const scale = SCALE_OPTIONS.find((s) => s.key === editScaleKey) ?? SCALE_OPTIONS[2];
    const ok = await onUpdate({
      id: editingId,
      name: editName.trim(),
      code: editCode.trim(),
      currency_name: editCurrency.trim(),
      available_currencies: parseCurrencyList(editCurrency, editExtraCurrencies),
      factions: original?.factions ?? [],
      unit_label: scale.unitLabel,
      unit_divisor: scale.unitDivisor,
      rate_unit_label: scale.rateUnitLabel,
      default_rate: editDefaultRate,
    });
    if (ok) {
      cancelEdit();
    }
  }

  async function submitCreate(e: SubmitEvent) {
    e.preventDefault();
    if (!newName.trim() || !newCurrency.trim() || busy) return;
    const scale = SCALE_OPTIONS.find((s) => s.key === newScaleKey) ?? SCALE_OPTIONS[2];
    const ok = await onCreate({
      name: newName.trim(),
      code: newCode.trim(),
      currency_name: newCurrency.trim(),
      available_currencies: parseCurrencyList(newCurrency, newExtraCurrencies),
      factions: [],
      unit_label: scale.unitLabel,
      unit_divisor: scale.unitDivisor,
      rate_unit_label: scale.rateUnitLabel,
      default_rate: newDefaultRate,
    });
    if (ok) {
      newName = "";
      newCode = "";
      newCurrency = "Gold";
      newExtraCurrencies = "";
      newScaleKey = "1M";
      newDefaultRate = 5000;
      newDefaultRateStr = formatNumberDots(5000);
    }
  }
</script>

<Dialog.Root
  bind:open
  onOpenChange={(isOpen) => {
    if (!isOpen) cancelEdit();
  }}
>
  <Dialog.Content class="sm:max-w-xl max-h-[88vh] overflow-y-auto bg-card border-border">
    <Dialog.Header>
      <Dialog.Title class="text-base font-bold flex items-center gap-2">
        <GameController class="w-5 h-5 text-primary" weight="duotone" />
        <span>{t("game.dialogTitle")}</span>
      </Dialog.Title>
      <Dialog.Description class="text-xs text-muted-foreground">
        {t("game.dialogDesc")}
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-1">
      <!-- Saved Games List -->
      <div class="space-y-2">
        <div class="text-[11px] font-bold uppercase tracking-wider text-muted-foreground">
          {t("game.savedListTitle")} ({games.length})
        </div>

        <div class="space-y-2 max-h-64 overflow-y-auto pr-1">
          {#each games as game (game.id)}
            {@const isActive = game.id === activeGameId}
            {@const isEditing = editingId === game.id}
            {@const canDelete = !game.is_builtin && !isActive}
            <div
              class={`p-3 rounded-xl border transition-colors ${
                isActive
                  ? "border-primary/40 bg-primary/5"
                  : "border-border bg-muted/20 hover:bg-muted/35"
              }`}
            >
              {#if isEditing}
                <div class="space-y-2.5">
                  <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                    <div class="space-y-1">
                      <Label class="text-[11px]">{t("game.nameLabel")}</Label>
                      <Input bind:value={editName} class="h-8 text-xs bg-background" />
                    </div>
                    <div class="space-y-1">
                      <Label class="text-[11px]">{t("game.codeLabel")}</Label>
                      <Input bind:value={editCode} class="h-8 text-xs bg-background" />
                    </div>
                  </div>

                  <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                    <div class="space-y-1">
                      <Label class="text-[11px]">{t("game.currencyLabel")}</Label>
                      <Input bind:value={editCurrency} class="h-8 text-xs bg-background" />
                    </div>
                    <div class="space-y-1">
                      <Label class="text-[11px]">{t("game.defaultRateLabel")}</Label>
                      <Input
                        type="text"
                        inputmode="numeric"
                        value={editDefaultRateStr}
                        oninput={(e) => handleRateText((e.currentTarget as HTMLInputElement).value, true)}
                        class="h-8 text-xs font-mono bg-background"
                      />
                    </div>
                  </div>

                  {#if game.id === "rf"}
                    <div class="flex items-center gap-1.5 flex-wrap">
                      <span class="text-[10.5px] text-muted-foreground font-medium">
                        {t("game.rfQuickPresetsLabel")}
                      </span>
                      {#each ["Disena", "Dalant", "CP", "Gold"] as presetCurrency}
                        <Button
                          type="button"
                          variant={editCurrency === presetCurrency ? "default" : "outline"}
                          size="sm"
                          class="h-6 px-2 text-[10.5px] cursor-pointer"
                          onclick={() => (editCurrency = presetCurrency)}
                        >
                          {presetCurrency}
                        </Button>
                      {/each}
                    </div>
                  {/if}

                  <div class="space-y-1">
                    <Label class="text-[11px]">{t("game.extraCurrenciesLabel")}</Label>
                    <Input
                      bind:value={editExtraCurrencies}
                      placeholder={t("game.extraCurrenciesPlaceholder")}
                      class="h-8 text-xs bg-background"
                    />
                  </div>

                  <div class="space-y-1">
                    <Label class="text-[11px]">{t("game.scaleLabel")}</Label>
                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-1.5">
                      {#each SCALE_OPTIONS as opt}
                        <button
                          type="button"
                          class={`px-2 py-1.5 rounded-lg border text-[11px] font-medium transition-colors cursor-pointer ${
                            editScaleKey === opt.key
                              ? "border-primary bg-primary/15 text-primary font-semibold"
                              : "border-border bg-background hover:bg-muted text-muted-foreground"
                          }`}
                          onclick={() => (editScaleKey = opt.key)}
                        >
                          {t(opt.labelKey)}
                        </button>
                      {/each}
                    </div>
                  </div>

                  <div class="flex justify-end gap-1.5 pt-1">
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      class="h-7 px-2.5 text-xs cursor-pointer"
                      onclick={cancelEdit}
                      disabled={busy}
                    >
                      {t("common.cancel")}
                    </Button>
                    <Button
                      type="button"
                      size="sm"
                      class="h-7 px-3 text-xs gap-1 cursor-pointer"
                      onclick={submitEdit}
                      disabled={busy || !editName.trim() || !editCurrency.trim()}
                    >
                      <Check class="w-3.5 h-3.5" />
                      <span>{t("game.saveEditBtn")}</span>
                    </Button>
                  </div>
                </div>
              {:else}
                <div class="flex items-center justify-between gap-3">
                  <div class="min-w-0 flex-1 space-y-0.5">
                    <div class="flex items-center gap-2 flex-wrap">
                      <span class="w-5 h-5 rounded bg-primary/10 text-primary border border-primary/20 flex items-center justify-center font-bold text-[10px] shrink-0">
                        {game.initial}
                      </span>
                      <span class="text-xs font-semibold text-foreground truncate">
                        {game.name}
                      </span>
                      {#if isActive}
                        <Badge
                          class="h-4.5 px-1.5 text-[10px] font-semibold bg-primary/15 text-primary border-primary/30"
                          variant="outline"
                        >
                          {t("game.activeBadge")}
                        </Badge>
                      {/if}
                      {#if game.is_builtin}
                        <Badge
                          class="h-4.5 px-1.5 text-[10px] font-normal text-muted-foreground border-border"
                          variant="outline"
                        >
                          {t("game.builtinBadge")}
                        </Badge>
                      {/if}
                    </div>
                    <div class="text-[11px] text-muted-foreground flex items-center gap-1.5 flex-wrap pl-7">
                      <span>{(game.available_currencies?.length ? game.available_currencies.join(", ") : game.currency_name || "Bits")}</span>
                      <span>·</span>
                      <span class="font-mono">{formatIdr(game.default_rate ?? 15000)}/{game.rate_unit_label || "1M"}</span>
                    </div>
                  </div>

                  <div class="flex items-center gap-1 shrink-0">
                    {#if !isActive}
                      <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        class="h-7 px-2.5 text-xs rounded-lg border-border hover:bg-primary hover:text-primary-foreground cursor-pointer"
                        onclick={() => onSwitch(game.id)}
                        disabled={busy}
                      >
                        {t("game.switchBtn")}
                      </Button>
                    {/if}

                    <Tooltip.Root>
                      <Tooltip.Trigger>
                        {#snippet child({ props })}
                          <Button
                            {...props}
                            type="button"
                            variant="ghost"
                            size="icon"
                            class="h-7 w-7 text-muted-foreground hover:text-foreground cursor-pointer"
                            onclick={() => startEdit(game)}
                            disabled={busy}
                            aria-label={t("game.editTooltip")}
                          >
                            <Pencil class="w-3.5 h-3.5" />
                          </Button>
                        {/snippet}
                      </Tooltip.Trigger>
                      <Tooltip.Content side="top" class="text-xs">
                        {t("game.editTooltip")}
                      </Tooltip.Content>
                    </Tooltip.Root>

                    <Tooltip.Root>
                      <Tooltip.Trigger>
                        {#snippet child({ props })}
                          <div {...props}>
                            <Button
                              type="button"
                              variant="ghost"
                              size="icon"
                              class={`h-7 w-7 ${
                                canDelete
                                  ? "text-muted-foreground hover:text-destructive cursor-pointer"
                                  : "text-muted-foreground/35 cursor-not-allowed"
                              }`}
                              onclick={() => {
                                if (canDelete) onRequestDelete(game);
                              }}
                              disabled={busy || !canDelete}
                              aria-label={t("game.deleteTooltip")}
                            >
                              <Trash2 class="w-3.5 h-3.5" />
                            </Button>
                          </div>
                        {/snippet}
                      </Tooltip.Trigger>
                      <Tooltip.Content side="top" class="text-xs">
                        {#if game.is_builtin}
                          {t("game.cannotDeleteBuiltin")}
                        {:else if isActive}
                          {t("game.cannotDeleteActive")}
                        {:else}
                          {t("game.deleteTooltip")}
                        {/if}
                      </Tooltip.Content>
                    </Tooltip.Root>
                  </div>
                </div>
              {/if}
            </div>
          {/each}
        </div>
      </div>

      <div class="border-t border-border"></div>

      <!-- Create Custom Game Form -->
      <form onsubmit={submitCreate} class="space-y-3">
        <div class="text-[11px] font-bold uppercase tracking-wider text-muted-foreground">
          {t("game.createSectionTitle")}
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
          <div class="space-y-1">
            <Label for="game-name-input" class="text-xs font-medium">
              {t("game.nameLabel")} <span class="text-destructive">*</span>
            </Label>
            <Input
              id="game-name-input"
              bind:value={newName}
              placeholder={t("game.namePlaceholder")}
              class="h-8.5 text-xs bg-background"
              disabled={busy}
              required
            />
          </div>
          <div class="space-y-1">
            <Label for="game-code-input" class="text-xs font-medium">
              {t("game.codeLabel")}
              <span class="text-[10.5px] text-muted-foreground font-normal">({t("common.optional")})</span>
            </Label>
            <Input
              id="game-code-input"
              bind:value={newCode}
              placeholder={t("game.codePlaceholder")}
              class="h-8.5 text-xs bg-background"
              disabled={busy}
            />
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
          <div class="space-y-1">
            <Label for="game-currency-input" class="text-xs font-medium">
              {t("game.currencyLabel")} <span class="text-destructive">*</span>
            </Label>
            <Input
              id="game-currency-input"
              bind:value={newCurrency}
              placeholder={t("game.currencyPlaceholder")}
              class="h-8.5 text-xs bg-background"
              disabled={busy}
              required
            />
          </div>
          <div class="space-y-1">
            <Label for="game-rate-input" class="text-xs font-medium">
              {t("game.defaultRateLabel")}
            </Label>
            <Input
              id="game-rate-input"
              type="text"
              inputmode="numeric"
              value={newDefaultRateStr}
              oninput={(e) => handleRateText((e.currentTarget as HTMLInputElement).value, false)}
              class="h-8.5 text-xs font-mono bg-background"
              disabled={busy}
            />
          </div>
        </div>

        <div class="space-y-1">
          <Label for="game-extra-currencies-input" class="text-xs font-medium">
            {t("game.extraCurrenciesLabel")}
            <span class="text-[10.5px] text-muted-foreground font-normal">({t("common.optional")})</span>
          </Label>
          <Input
            id="game-extra-currencies-input"
            bind:value={newExtraCurrencies}
            placeholder={t("game.extraCurrenciesPlaceholder")}
            class="h-8.5 text-xs bg-background"
            disabled={busy}
          />
        </div>

        <div class="space-y-1.5">
          <Label class="text-xs font-medium">{t("game.scaleLabel")}</Label>
          <div class="grid grid-cols-2 sm:grid-cols-4 gap-1.5">
            {#each SCALE_OPTIONS as opt}
              <button
                type="button"
                class={`px-2 py-1.5 rounded-lg border text-[11px] font-medium transition-colors cursor-pointer ${
                  newScaleKey === opt.key
                    ? "border-primary bg-primary/15 text-primary font-semibold"
                    : "border-border bg-muted/20 hover:bg-muted/40 text-muted-foreground"
                }`}
                onclick={() => (newScaleKey = opt.key)}
                disabled={busy}
              >
                {t(opt.labelKey)}
              </button>
            {/each}
          </div>
        </div>

        <div class="flex justify-end gap-2 pt-1">
          <Button
            type="button"
            variant="ghost"
            size="sm"
            class="text-xs cursor-pointer"
            onclick={() => (open = false)}
          >
            {t("common.close")}
          </Button>
          <Button
            type="submit"
            size="sm"
            class="h-8.5 px-3.5 text-xs gap-1.5 cursor-pointer"
            disabled={busy || !newName.trim() || !newCurrency.trim()}
          >
            <Plus class="w-3.5 h-3.5" weight="bold" />
            <span>{t("game.createBtn")}</span>
          </Button>
        </div>
      </form>
    </div>
  </Dialog.Content>
</Dialog.Root>
