<script setup lang="ts">
import { ref } from 'vue'
import AnonymizeOptions from '@/components/AnonymizeOptions.vue'
import AnswerResult from '@/components/AnswerResult.vue'
import AppFooter from '@/components/AppFooter.vue'
import BaseAlert from '@/components/BaseAlert.vue'
import BaseCard from '@/components/BaseCard.vue'
import IntroCard from '@/components/IntroCard.vue'
import ReplayDropzone from '@/components/ReplayDropzone.vue'
import { useAnonymizerStore } from '@/stores/anonymizer'

const anonymizer = useAnonymizerStore()
const removeChat = ref(true)

function onFile(file: File) {
  anonymizer.run(file, { removeChat: removeChat.value })
}
</script>

<template>
  <div :class="['container', $style.page]">
    <main :class="$style.main">
      <IntroCard />
      <BaseCard>
        <AnonymizeOptions v-model:remove-chat="removeChat" />
        <ReplayDropzone :disabled="anonymizer.status === 'working'" @file="onFile" />
        <p v-if="anonymizer.status === 'working'" :class="$style.working" role="status">
          Anonymizing {{ anonymizer.fileName }}…
        </p>
        <BaseAlert v-if="anonymizer.status === 'error'" tone="error" role="alert">
          Could not anonymize {{ anonymizer.fileName }}: {{ anonymizer.error }}
        </BaseAlert>
      </BaseCard>
      <AnswerResult v-if="anonymizer.status === 'done' && anonymizer.result" :result="anonymizer.result" />
    </main>
    <AppFooter />
  </div>
</template>

<style module>
.page {
  padding: 0 var(--space-4) var(--space-4);
}
.main {
  margin-top: var(--space-10);
}
.working {
  margin-top: var(--space-4);
  color: var(--color-text-muted);
}
</style>
