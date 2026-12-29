<script setup lang="ts">
import type { PlayerColors, PlayerNames } from '@/stores/anonymizer'

const removeChat = defineModel<boolean>('removeChat', { required: true })
const names = defineModel<PlayerNames>('names', { required: true })
const colors = defineModel<PlayerColors>('colors', { required: true })

const nameModes: { value: PlayerNames; label: string; hint?: string }[] = [
  { value: 'numbers', label: 'Player 1, Player 2, …' },
  { value: 'heroes', label: 'Random heroes', hint: '(such as Joan of Arc or Genghis Khan)' }
]
const colorModes: { value: PlayerColors; label: string; hint?: string }[] = [
  { value: 'original', label: 'Original' },
  { value: 'shuffled', label: 'Shuffled', hint: '(every player gets another colour)' },
  { value: 'ordered', label: 'By player number', hint: '(Player 1 blue, Player 2 red, …)' }
]
</script>

<template>
  <fieldset :class="$style.options">
    <legend class="sr-only">Options</legend>
    <label :class="$style.option">
      <input v-model="removeChat" type="checkbox" />
      Remove the chat
      <span :class="$style.hint">(otherwise kept, with player names replaced)</span>
    </label>
  </fieldset>
  <fieldset :class="[$style.options, $style.group]">
    <legend :class="$style.legend">Player names</legend>
    <label v-for="mode in nameModes" :key="mode.value" :class="$style.option">
      <input v-model="names" type="radio" name="names" :value="mode.value" />
      {{ mode.label }}
      <span v-if="mode.hint" :class="$style.hint">{{ mode.hint }}</span>
    </label>
  </fieldset>
  <fieldset :class="[$style.options, $style.group]">
    <legend :class="$style.legend">Player colours</legend>
    <label v-for="mode in colorModes" :key="mode.value" :class="$style.option">
      <input v-model="colors" type="radio" name="colors" :value="mode.value" />
      {{ mode.label }}
      <span v-if="mode.hint" :class="$style.hint">{{ mode.hint }}</span>
    </label>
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
.group {
  margin-top: var(--space-4);
}
.legend {
  padding: 0;
  margin-bottom: var(--space-2);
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
