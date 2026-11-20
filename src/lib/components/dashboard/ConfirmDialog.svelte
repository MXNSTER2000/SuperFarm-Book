<script lang="ts">
  /**
   * ConfirmDialog Component
   * macOS-styled confirmation & alert modal dialog replacing browser native confirm() and alert().
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { WarningCircleIcon as WarningCircle, InfoIcon as Info } from "phosphor-svelte";

  let {
    open = $bindable(false),
    title = "Confirm Action",
    description = "Are you sure you want to proceed?",
    confirmText = "Confirm",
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
  <Dialog.Content class="sm:max-w-md bg-card border-border shadow-xl">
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
          <Dialog.Title class="text-base font-bold text-foreground">{title}</Dialog.Title>
          <Dialog.Description class="text-xs text-muted-foreground leading-relaxed">
            {description}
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
          Cancel
        </Button>
      {/if}
      <Button
        variant={confirmVariant}
        size="sm"
        class="h-8.5 rounded-lg px-4 text-xs font-semibold cursor-pointer"
        onclick={handleConfirm}
      >
        {confirmText}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
