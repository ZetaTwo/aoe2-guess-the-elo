<script setup lang="ts">
import BaseButton from '@/components/BaseButton.vue'
import BaseCard from '@/components/BaseCard.vue'
import type { AnonymizeResult } from '@/stores/anonymizer'

const props = defineProps<{ result: AnonymizeResult }>()

function download(data: BlobPart, type: string, name: string) {
  const url = URL.createObjectURL(new Blob([data], { type }))
  const link = document.createElement('a')
  link.href = url
  link.download = name
  link.click()
  URL.revokeObjectURL(url)
}

function downloadReplay() {
  download(
    props.result.replay as Uint8Array<ArrayBuffer>,
    'application/octet-stream',
    `${props.result.fileStem}.aoe2record`
  )
}

function downloadAnswers() {
  download(props.result.answerMarkdown, 'text/markdown', `${props.result.fileStem}-answers.md`)
}
</script>

<template>
  <BaseCard spacing="top">
    <h2 :class="$style.title">Done: {{ result.fileStem }}</h2>
    <div :class="$style.actions">
      <BaseButton variant="primary" size="lg" data-testid="download-replay" @click="downloadReplay">
        Download replay
      </BaseButton>
      <BaseButton size="lg" data-testid="download-answers" @click="downloadAnswers">
        Download answers
      </BaseButton>
    </div>
    <details :class="$style.answers">
      <summary>Show the answers (spoiler)</summary>
      <p v-if="!result.answerTable.rated" :class="$style.note">
        This game has no ratings: it was not a ranked game.
      </p>
      <div :class="$style.scroll">
        <table :class="$style.table" data-testid="answers">
          <thead>
            <tr>
              <th v-for="cell in result.answerTable.header" :key="cell">{{ cell }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(row, index) in result.answerTable.rows" :key="index">
              <td v-for="(cell, column) in row" :key="column">
                <a v-if="cell.link" :href="cell.link" target="_blank" rel="noopener">{{
                  cell.text
                }}</a>
                <template v-else>{{ cell.text }}</template>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </details>
  </BaseCard>
</template>

<style module>
.title {
  font-size: var(--font-size-xl);
  font-weight: 600;
  margin-bottom: var(--space-4);
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-4);
}
.answers {
  margin-top: var(--space-4);
}
.answers summary {
  cursor: pointer;
  color: var(--color-accent-text);
}
.note {
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}
.scroll {
  overflow-x: auto;
  margin-top: var(--space-2);
}
.table {
  border-collapse: collapse;
  width: 100%;
  font-size: var(--font-size-sm);
}
.table th,
.table td {
  text-align: left;
  padding: var(--space-1) var(--space-3);
  border-bottom: 1px solid var(--color-border-default);
  white-space: nowrap;
}
.table th {
  color: var(--color-text-secondary);
  font-weight: 600;
}
</style>
