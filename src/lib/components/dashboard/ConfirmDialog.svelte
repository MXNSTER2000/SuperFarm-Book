<script lang="ts">
  /**
   * ConfirmDialog Component
   * macOS-styled confirmation & alert modal dialog replacing browser native confirm() and alert().
   * Supports reactive i18n translations.
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { WarningCircleIcon as WarningCircle, InfoIcon as Info } from "phosphor-svelte";
  import { t } from "$lib/i18n/index.svelte.js";

  let {
    open = $bindable(false),
    title = "",
    description = "",
    confirmText = "",
    confirmVariant = "destructive",
    isAlert = false,
    onConfirm = () => {},
    onCancel = () => {},
  }: {
    open: boolean;
    title?: string;
    description?: string;
    confirmText?: string;
    confirmVariant?: "default" | "destructive" | "outline" | "secondary";
    isAlert?: boolean;
    onConfirm?: () => void;
    onCancel?: () => void;
  } = $props();

  let resolvedTitle = $derived(title || t('common.confirmAction'));
  let resolvedDescription = $derived(description || t('common.proceedConfirm'));
  let resolvedConfirmText = $derived(confirmText || (isAlert ? t('common.ok') : t('common.confirm')));

  function handleConfirm() {
    open = false;
    onConfirm();
  }

  function handleCancel() {
    open = false;
    onCancel();
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content
    data-confirm-dialog="true"
    class="z-[100] sm:max-w-md bg-card border-border shadow-2xl"
    overlayClass="z-[99]"
  >
    <Dialog.Header>
      <div class="flex items-start gap-3">
        {#if confirmVariant === "destructive"}
          <div class="w-9 h-9 rounded-xl bg-destructive/10 text-destructive flex items-center justify-center shrink-0">
            <WarningCircle class="w-5 h-5" />
          </div>
        {:else}
          <div class="w-9 h-9 rounded-xl bg-primary/10 text-primary flex items-center justify-center shrink-0">
            <Info class="w-5 h-5" />
          </div>
        {/if}
        <div class="space-y-1">
          <Dialog.Title class="text-base font-bold text-foreground">{resolvedTitle}</Dialog.Title>
          <Dialog.Description class="text-xs text-muted-foreground leading-relaxed">
            {resolvedDescription}
          </Dialog.Description>
        </div>
      </div>
    </Dialog.Header>

    <Dialog.Footer class="mt-4 flex flex-row items-center justify-end gap-2">
      {#if !isAlert}
        <Button
          variant="outline"
          size="sm"
          class="h-8.5 rounded-lg px-3.5 text-xs cursor-pointer"
          onclick={handleCancel}
        >
          {t('common.cancel')}
        </Button>
      {/if}
      <Button
        variant={confirmVariant}
        size="sm"
        class="h-8.5 rounded-lg px-4 text-xs font-semibold cursor-pointer"
        onclick={handleConfirm}
      >
        {resolvedConfirmText}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
