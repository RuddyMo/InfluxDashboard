<script setup lang="ts">
const features = [
  {
    title: 'Publication en un clic',
    text: 'Importez votre vidéo une seule fois, adaptez la légende pour chaque réseau et publiez partout en même temps.',
    iconBg: 'bg-primary',
    iconStroke: '#FFFFFF',
    paths: ['M12 16V4M7 9l5-5 5 5M4 20h16'],
    rect: false,
  },
  {
    title: 'Calendrier éditorial',
    text: "Planifiez vos publications à l'avance et visualisez votre semaine en un coup d'œil pour garder un rythme régulier.",
    iconBg: 'bg-coral',
    iconStroke: '#1F2430',
    paths: ['M3 10h18M8 3v4M16 3v4'],
    rect: true,
  },
  {
    title: 'Statistiques unifiées',
    text: "Vues, engagement, durée de visionnage et croissance de l'audience, vidéo par vidéo et réseau par réseau.",
    iconBg: 'bg-sun',
    iconStroke: '#1F2430',
    paths: ['M4 20V10M10 20V4M16 20v-7M22 20H2'],
    rect: false,
  },
]
</script>

<template>
  <section id="fonctions" class="container-page flex flex-col gap-12 pt-24 pb-10">
    <div class="flex max-w-[680px] flex-col gap-4">
      <h2 class="text-[36px] leading-[1.08] tracking-[-0.02em] sm:text-section">
        Tout ce qu'il faut pour gérer votre contenu
      </h2>
      <p class="text-lg text-ink-secondary">
        Fini les allers-retours entre dix applications. Importez une vidéo, choisissez vos réseaux,
        et suivez ses résultats.
      </p>
    </div>
    <div class="flex flex-wrap gap-5">
      <article
        v-for="feature in features"
        :key="feature.title"
        class="flex flex-[1_1_320px] flex-col gap-4 rounded-card border border-line bg-card p-8"
      >
        <div class="flex size-12 items-center justify-center rounded-tile" :class="feature.iconBg">
          <svg
            width="24"
            height="24"
            viewBox="0 0 24 24"
            fill="none"
            :stroke="feature.iconStroke"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <rect v-if="feature.rect" x="3" y="5" width="18" height="16" rx="3" />
            <path v-for="path in feature.paths" :key="path" :d="path" />
          </svg>
        </div>
        <h3 class="text-card-title">{{ feature.title }}</h3>
        <p class="text-ink-secondary">{{ feature.text }}</p>
      </article>
    </div>
  </section>
</template>
