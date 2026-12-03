<script setup lang="ts">
const kpis = [
  { label: 'Vues', value: '248 K', delta: '+18 %' },
  { label: 'Engagement', value: '6,4 %', delta: '+1,2 pt' },
  { label: 'Abonnés', value: '+3,2 K', delta: '+9 %' },
]

const bars = [40, 62, 48, 80, 70, 96, 64, 88, 108, 84, 118, 104].map((height, index) => ({
  height,
  highlighted: index === 10,
}))

const queue = [
  {
    title: 'Ma routine du matin',
    networks: 'TikTok · Instagram · YouTube',
    when: "Aujourd'hui 18:00",
  },
  { title: 'Test du nouveau micro', networks: 'YouTube · X', when: 'Demain 12:30' },
]
</script>

<template>
  <div
    class="flex min-w-0 flex-[1_1_460px] flex-col gap-5 rounded-card border border-line bg-card p-6"
  >
    <div class="flex flex-wrap items-center justify-between gap-3">
      <p class="font-semibold">Aperçu des 30 derniers jours</p>
      <p class="text-xs text-ink-muted">Données de démonstration</p>
    </div>

    <div class="flex flex-wrap gap-3">
      <div
        v-for="kpi in kpis"
        :key="kpi.label"
        class="flex flex-[1_1_110px] flex-col gap-1 rounded-tile bg-tile px-4 py-3.5"
      >
        <p class="text-xs text-ink-muted">{{ kpi.label }}</p>
        <p class="font-display text-[26px] leading-tight font-extrabold">{{ kpi.value }}</p>
        <p class="text-xs text-primary">{{ kpi.delta }}</p>
      </div>
    </div>

    <div class="flex h-[140px] items-end gap-2 rounded-tile bg-tile p-4" aria-hidden="true">
      <div
        v-for="(bar, index) in bars"
        :key="index"
        class="flex-1 rounded-t-md"
        :class="bar.highlighted ? 'bg-primary' : 'bg-primary-muted'"
        :style="{ height: `${bar.height}px` }"
      />
    </div>

    <div class="flex flex-col gap-2.5">
      <div
        v-for="item in queue"
        :key="item.title"
        class="flex items-center justify-between gap-3 rounded-tile bg-tile px-4 py-3"
      >
        <div class="flex min-w-0 items-center gap-3">
          <div class="size-11 flex-none rounded-[10px] bg-line" />
          <div class="min-w-0">
            <p class="text-sm font-medium">{{ item.title }}</p>
            <p class="text-xs text-ink-muted">{{ item.networks }}</p>
          </div>
        </div>
        <span
          class="rounded-full bg-primary px-2.5 py-1 text-xs font-semibold whitespace-nowrap text-white"
        >
          {{ item.when }}
        </span>
      </div>
    </div>
  </div>
</template>
