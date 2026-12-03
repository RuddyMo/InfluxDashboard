<script setup lang="ts">
import DashboardPreview from './DashboardPreview.vue'
</script>

<template>
  <section class="container-page flex flex-wrap items-center gap-14 pt-14 pb-[72px]">
    <div class="flex min-w-0 flex-[1_1_480px] flex-col gap-7">
      <span
        class="self-start rounded-full bg-primary-soft px-3.5 py-2 text-[13px] font-medium text-primary"
      >
        Pour les créateurs et les influenceurs
      </span>
      <h1 class="text-[44px] leading-[1.02] tracking-[-0.02em] sm:text-hero">
        Publiez partout.<br />Comprenez ce qui marche.
      </h1>
      <p class="max-w-[520px] text-body-lg text-ink-secondary">
        InfluxDashboard réunit la publication de vos vidéos sur tous vos réseaux et le suivi de vos
        performances dans un seul tableau de bord.
      </p>
      <div class="flex flex-wrap gap-3.5">
        <a href="/dashboard" class="btn btn-primary px-7 py-4">Essayer gratuitement</a>
        <a href="/dashboard" class="btn btn-secondary px-7 py-4">Voir le dashboard</a>
      </div>
      <p class="text-sm text-ink-muted">
        Sans carte bancaire. Connectez vos comptes en quelques minutes.
      </p>
    </div>
    <DashboardPreview />
  </section>
</template>
