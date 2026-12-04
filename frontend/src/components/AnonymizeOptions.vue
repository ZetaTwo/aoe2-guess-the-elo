<script setup lang="ts">
const removeChat = defineModel<boolean>('removeChat', { required: true })
</script>

<template>
  <fieldset :class="$style.options">
    <legend class="sr-only">Options</legend>
    <label :class="$style.option">
      <input v-model="removeChat" type="checkbox" />
      Remove the chat
      <span :class="$style.hint">(otherwise kept, with player names replaced)</span>
    </label>
    <p :class="$style.hint">
      An intro message at the start of the replay says it was anonymized and where.
    </p>
  </fieldset>
</template>

<style module>
.options {
  border: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}
.option {
  display: flex;
  gap: var(--space-2);
  align-items: baseline;
  cursor: pointer;
}
.hint {
  font-size: var(--font-size-sm);
  color: var(--color-text-muted);
}
</style>
