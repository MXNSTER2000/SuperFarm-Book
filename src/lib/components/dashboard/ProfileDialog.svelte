<script lang="ts">
  /**
   * ProfileDialog Component
   * Manage isolated ledger save data profiles: switch, create (blank or cloned),
   * rename/edit notes, and delete inactive profiles.
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import {
    UserSwitch,
    PlusIcon as Plus,
    PencilSimpleIcon as Pencil,
    TrashIcon as Trash2,
    Copy,
    FolderOpen,
    CheckIcon as Check,
  } from "phosphor-svelte";
  import { t } from "$lib/i18n/index.svelte.js";
  import type {
    ProfileEntry,
    CreateProfileInput,
    UpdateProfileInput,
  } from "$lib/types.js";

  let {
    open = $bindable(false),
    profiles = [],
    activeProfileId = "default",
    busy = false,
    onSwitch = async (_id: string) => {},
    onCreate = async (_input: CreateProfileInput) => true,
    onUpdate = async (_input: UpdateProfileInput) => true,
    onRequestDelete = (_profile: ProfileEntry) => {},
  }: {
    open: boolean;
    profiles: ProfileEntry[];
    activeProfileId: string;
    busy?: boolean;
    onSwitch: (profileId: string) => Promise<void> | void;
    onCreate: (input: CreateProfileInput) => Promise<boolean>;
    onUpdate: (input: UpdateProfileInput) => Promise<boolean>;
    onRequestDelete: (profile: ProfileEntry) => void;
  } = $props();

  // Create form state
  let newName = $state("");
  let newNotes = $state("");
  let newMode = $state<"blank" | "clone_current">("blank");

  // Inline edit state
  let editingId = $state<string | null>(null);
  let editName = $state("");
  let editNotes = $state("");

  function startEdit(profile: ProfileEntry) {
    editingId = profile.id;
    editName = profile.name;
    editNotes = profile.notes ?? "";
  }

  function cancelEdit() {
    editingId = null;
    editName = "";
    editNotes = "";
  }

  async function submitEdit() {
    if (!editingId || !editName.trim() || busy) return;
    const ok = await onUpdate({
      id: editingId,
      name: editName.trim(),
      notes: editNotes.trim() || null,
    });
    if (ok) {
      cancelEdit();
    }
  }

  async function submitCreate(e: SubmitEvent) {
    e.preventDefault();
    if (!newName.trim() || busy) return;
    const ok = await onCreate({
      name: newName.trim(),
      notes: newNotes.trim() || null,
      mode: newMode,
    });
    if (ok) {
      newName = "";
      newNotes = "";
      newMode = "blank";
    }
  }

  function formatShortDate(iso: string): string {
    if (!iso) return "";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return iso.slice(0, 10);
    return d.toLocaleDateString(undefined, {
      year: "numeric",
      month: "short",
      day: "numeric",
    });
  }
</script>

<Dialog.Root
  bind:open
  onOpenChange={(isOpen) => {
    if (!isOpen) cancelEdit();
  }}
>
  <Dialog.Content class="sm:max-w-lg max-h-[88vh] overflow-y-auto bg-card border-border">
    <Dialog.Header>
      <Dialog.Title class="text-base font-bold flex items-center gap-2">
        <UserSwitch class="w-5 h-5 text-primary" weight="duotone" />
        <span>{t("profile.dialogTitle")}</span>
      </Dialog.Title>
      <Dialog.Description class="text-xs text-muted-foreground">
        {t("profile.dialogDesc")}
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-1">
      <!-- Saved Profiles List -->
      <div class="space-y-2">
        <div class="text-[11px] font-bold uppercase tracking-wider text-muted-foreground">
          {t("profile.savedListTitle")} ({profiles.length})
        </div>

        <div class="space-y-2 max-h-60 overflow-y-auto pr-1">
          {#each profiles as profile (profile.id)}
            {@const isActive = profile.id === activeProfileId}
            {@const isEditing = editingId === profile.id}
            {@const canDelete = !isActive && profiles.length > 1}
            <div
              class={`p-3 rounded-xl border transition-colors ${
                isActive
                  ? "border-primary/40 bg-primary/5"
                  : "border-border bg-muted/20 hover:bg-muted/35"
              }`}
            >
              {#if isEditing}
                <div class="space-y-2">
                  <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                    <Input
                      bind:value={editName}
                      placeholder={t("profile.namePlaceholder")}
                      class="h-8 text-xs bg-background"
                      onkeydown={(e) => {
                        if (e.key === "Enter") {
                          e.preventDefault();
                          submitEdit();
                        } else if (e.key === "Escape") {
                          cancelEdit();
                        }
                      }}
                    />
                    <Input
                      bind:value={editNotes}
                      placeholder={`${t("profile.notesLabel")} (${t("common.optional")})`}
                      class="h-8 text-xs bg-background"
                      onkeydown={(e) => {
                        if (e.key === "Enter") {
                          e.preventDefault();
                          submitEdit();
                        } else if (e.key === "Escape") {
                          cancelEdit();
                        }
                      }}
                    />
                  </div>
                  <div class="flex justify-end gap-1.5">
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      class="h-7 px-2.5 text-xs cursor-pointer"
                      onclick={cancelEdit}
                      disabled={busy}
                    >
                      {t("profile.cancelEditBtn")}
                    </Button>
                    <Button
                      type="button"
                      size="sm"
                      class="h-7 px-3 text-xs gap-1 cursor-pointer"
                      onclick={submitEdit}
                      disabled={busy || !editName.trim()}
                    >
                      <Check class="w-3.5 h-3.5" />
                      <span>{t("profile.saveRenameBtn")}</span>
                    </Button>
                  </div>
                </div>
              {:else}
                <div class="flex items-center justify-between gap-3">
                  <div class="min-w-0 flex-1 space-y-0.5">
                    <div class="flex items-center gap-2 flex-wrap">
                      <span class="text-xs font-semibold text-foreground truncate">
                        {profile.name}
                      </span>
                      {#if isActive}
                        <Badge
                          class="h-4.5 px-1.5 text-[10px] font-semibold bg-primary/15 text-primary border-primary/30"
                          variant="outline"
                        >
                          {t("profile.activeBadge")}
                        </Badge>
                      {/if}
                    </div>
                    <div class="text-[11px] text-muted-foreground flex items-center gap-2 flex-wrap">
                      {#if profile.notes}
                        <span class="truncate max-w-[230px]">{profile.notes}</span>
                        <span>·</span>
                      {/if}
                      <span>{t("profile.createdAtLabel")}: {formatShortDate(profile.created_at)}</span>
                    </div>
                  </div>

                  <div class="flex items-center gap-1 shrink-0">
                    {#if !isActive}
                      <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        class="h-7 px-2.5 text-xs rounded-lg border-border hover:bg-primary hover:text-primary-foreground cursor-pointer"
                        onclick={() => onSwitch(profile.id)}
                        disabled={busy}
                      >
                        {t("profile.switchBtn")}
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
                            onclick={() => startEdit(profile)}
                            disabled={busy}
                            aria-label={t("profile.editTooltip")}
                          >
                            <Pencil class="w-3.5 h-3.5" />
                          </Button>
                        {/snippet}
                      </Tooltip.Trigger>
                      <Tooltip.Content side="top" class="text-xs">
                        {t("profile.editTooltip")}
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
                                if (canDelete) onRequestDelete(profile);
                              }}
                              disabled={busy || !canDelete}
                              aria-label={t("profile.deleteTooltip")}
                            >
                              <Trash2 class="w-3.5 h-3.5" />
                            </Button>
                          </div>
                        {/snippet}
                      </Tooltip.Trigger>
                      <Tooltip.Content side="top" class="text-xs">
                        {#if isActive}
                          {t("profile.cannotDeleteActive")}
                        {:else if profiles.length <= 1}
                          {t("profile.cannotDeleteLast")}
                        {:else}
                          {t("profile.deleteTooltip")}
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

      <!-- Create New Profile Form -->
      <form onsubmit={submitCreate} class="space-y-3">
        <div class="text-[11px] font-bold uppercase tracking-wider text-muted-foreground">
          {t("profile.createSectionTitle")}
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
          <div class="space-y-1">
            <Label for="profile-name-input" class="text-xs font-medium">
              {t("profile.nameLabel")} <span class="text-destructive">*</span>
            </Label>
            <Input
              id="profile-name-input"
              bind:value={newName}
              placeholder={t("profile.namePlaceholder")}
              class="h-8.5 text-xs bg-background"
              disabled={busy}
              required
            />
          </div>
          <div class="space-y-1">
            <Label for="profile-notes-input" class="text-xs font-medium">
              {t("profile.notesLabel")}
              <span class="text-[10.5px] text-muted-foreground font-normal">({t("common.optional")})</span>
            </Label>
            <Input
              id="profile-notes-input"
              bind:value={newNotes}
              placeholder={t("profile.notesPlaceholder")}
              class="h-8.5 text-xs bg-background"
              disabled={busy}
            />
          </div>
        </div>

        <div class="space-y-1.5">
          <Label class="text-xs font-medium">{t("profile.modeLabel")}</Label>
          <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
            <button
              type="button"
              class={`p-2.5 rounded-xl border text-left transition-all cursor-pointer ${
                newMode === "blank"
                  ? "border-primary bg-primary/10 shadow-xs"
                  : "border-border bg-muted/20 hover:bg-muted/40"
              }`}
              onclick={() => (newMode = "blank")}
              disabled={busy}
            >
              <div class="flex items-center gap-1.5 text-xs font-semibold text-foreground">
                <FolderOpen class="w-3.5 h-3.5 text-primary" />
                <span>{t("profile.modeBlankTitle")}</span>
              </div>
              <p class="text-[10.5px] text-muted-foreground mt-0.5 leading-snug">
                {t("profile.modeBlankDesc")}
              </p>
            </button>

            <button
              type="button"
              class={`p-2.5 rounded-xl border text-left transition-all cursor-pointer ${
                newMode === "clone_current"
                  ? "border-primary bg-primary/10 shadow-xs"
                  : "border-border bg-muted/20 hover:bg-muted/40"
              }`}
              onclick={() => (newMode = "clone_current")}
              disabled={busy}
            >
              <div class="flex items-center gap-1.5 text-xs font-semibold text-foreground">
                <Copy class="w-3.5 h-3.5 text-primary" />
                <span>{t("profile.modeCloneTitle")}</span>
              </div>
              <p class="text-[10.5px] text-muted-foreground mt-0.5 leading-snug">
                {t("profile.modeCloneDesc")}
              </p>
            </button>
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
            disabled={busy || !newName.trim()}
          >
            <Plus class="w-3.5 h-3.5" weight="bold" />
            <span>{t("profile.createBtn")}</span>
          </Button>
        </div>
      </form>
    </div>
  </Dialog.Content>
</Dialog.Root>
