<script lang="ts">
  /**
   * BackupDialog Component
   * Clear modal dialog for Exporting (Backup) and Importing (Restore) JSON database files
   * using native OS File Explorer Save/Open dialogs.
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import {
    FloppyDisk,
    FolderOpen,
    ShieldCheck,
  } from "phosphor-svelte";
  import { t } from "$lib/i18n/index.svelte.js";

  let {
    open = $bindable(false),
    onExportJson = () => {},
    onImportJson = () => {},
  }: {
    open: boolean;
    onExportJson: () => void;
    onImportJson: () => void;
  } = $props();
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="sm:max-w-md bg-card border-border">
    <Dialog.Header>
      <Dialog.Title class="text-base font-bold flex items-center gap-2">
        <ShieldCheck class="w-5 h-5 text-primary" weight="duotone" />
        <span>{t("backup.dialogTitle")}</span>
      </Dialog.Title>
      <Dialog.Description class="text-xs text-muted-foreground">
        {t("backup.dialogDesc")}
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-3 py-2">
      <!-- Export / Save Backup -->
      <div
        class="p-3.5 rounded-xl border border-border bg-muted/20 flex items-center justify-between gap-3"
      >
        <div class="space-y-0.5">
          <div class="text-xs font-semibold text-foreground">
            {t("backup.exportTitle")}
          </div>
          <p class="text-[11px] text-muted-foreground leading-relaxed">
            {t("backup.exportDesc")}
          </p>
        </div>
        <Button
          size="sm"
          class="h-8.5 px-3 text-xs rounded-lg gap-1.5 shrink-0 cursor-pointer"
          onclick={() => {
            open = false;
            onExportJson();
          }}
        >
          <FloppyDisk class="w-4 h-4" />
          <span>{t("backup.exportBtn")}</span>
        </Button>
      </div>

      <!-- Import / Restore Backup -->
      <div
        class="p-3.5 rounded-xl border border-border bg-muted/20 flex items-center justify-between gap-3"
      >
        <div class="space-y-0.5">
          <div class="text-xs font-semibold text-foreground">
            {t("backup.importTitle")}
          </div>
          <p class="text-[11px] text-muted-foreground leading-relaxed">
            {t("backup.importDesc")}
          </p>
        </div>
        <Button
          variant="outline"
          size="sm"
          class="h-8.5 px-3 text-xs rounded-lg gap-1.5 shrink-0 cursor-pointer border-border hover:bg-muted"
          onclick={() => {
            open = false;
            onImportJson();
          }}
        >
          <FolderOpen class="w-4 h-4 text-primary" />
          <span>{t("backup.importBtn")}</span>
        </Button>
      </div>
    </div>

    <Dialog.Footer>
      <Button
        variant="ghost"
        size="sm"
        class="text-xs cursor-pointer"
        onclick={() => (open = false)}
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
