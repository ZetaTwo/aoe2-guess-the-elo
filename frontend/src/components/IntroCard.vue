<script setup lang="ts">
import BaseCard from '@/components/BaseCard.vue'
import playerList from '@/assets/player-list.png'
</script>

<template>
  <BaseCard spacing="bottom">
    <h1 :class="$style.title">AoE2 Guess the Elo</h1>
    <div :class="$style.body">
      <div :class="$style.text">
        <p>
          Turn an Age of Empires II: Definitive Edition replay into a game of Guess the Elo. Player
          names, profiles, lobby details and post-game ratings are removed, so whoever watches it
          has to judge the players by their play alone.
        </p>
        <p>
          You get the anonymized replay to share and an answers file with the real ratings to
          reveal afterwards.
        </p>
      </div>
      <img
        :class="$style.image"
        :src="playerList"
        alt="An anonymized replay in CaptureAge: eight players named Player 1 to Player 8"
        width="356"
        height="340"
      />
    </div>
  </BaseCard>
</template>

<style module>
.title {
  font-size: var(--font-size-3xl);
  text-align: center;
  margin-bottom: var(--space-4);
}
.body {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-6);
  align-items: center;
  justify-content: center;
}
.text {
  flex: 1 1 20rem;
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}
.image {
  flex: 0 0 auto;
  max-width: 14rem;
  height: auto;
  border-radius: var(--radius-md);
}
</style>
