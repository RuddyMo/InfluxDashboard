<script setup lang="ts">
const steps = [
  {
    number: '01',
    title: 'Connectez vos comptes',
    text: 'Reliez vos réseaux sociaux en toute sécurité depuis le dashboard.',
  },
  {
    number: '02',
    title: 'Publiez ou planifiez',
    text: 'Téléversez la vidéo, rédigez vos légendes et choisissez le moment idéal.',
  },
  {
    number: '03',
    title: 'Analysez et progressez',
    text: 'Repérez vos meilleurs contenus et concentrez vos efforts sur ce qui fonctionne.',
  },
]
</script>

<template>
  <section id="etapes" class="container-page flex flex-col gap-12 py-[72px]">
    <h2 class="text-[36px] leading-[1.08] tracking-[-0.02em] sm:text-section">
      Trois étapes, zéro friction
    </h2>
    <ol class="flex flex-wrap gap-5">
      <li
        v-for="step in steps"
        :key="step.number"
        class="flex flex-[1_1_280px] flex-col gap-3 border-t-2 border-primary pt-5"
      >
        <span class="font-display text-[40px] leading-tight font-extrabold text-primary">
          {{ step.number }}
        </span>
        <h3 class="text-xl">{{ step.title }}</h3>
        <p class="text-ink-secondary">{{ step.text }}</p>
      </li>
    </ol>
  </section>
</template>
