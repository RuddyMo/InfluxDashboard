<script setup lang="ts">
const networks = ['TikTok', 'Instagram', 'YouTube', 'X', 'LinkedIn', 'Facebook']
</script>

<template>
  <div class="border-y border-divider">
    <div class="container-page flex flex-wrap items-center justify-center gap-x-8 gap-y-3 py-7">
      <span class="text-sm text-ink-muted">Publiez sur</span>
      <span
        v-for="network in networks"
        :key="network"
        class="font-display text-lg font-semibold text-ink-secondary"
      >
        {{ network }}
      </span>
    </div>
  </div>
</template>
