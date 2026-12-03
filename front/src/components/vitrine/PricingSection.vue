<script setup lang="ts">
const plans = [
  {
    name: 'Découverte',
    price: '[PRIX]',
    features: ['[X] réseaux connectés', 'Statistiques essentielles', 'Publication immédiate'],
    cta: 'Commencer',
    featured: false,
  },
  {
    name: 'Créateur',
    price: '[PRIX]',
    features: [
      '[X] réseaux connectés',
      'Planification et calendrier',
      'Statistiques détaillées par vidéo',
    ],
    cta: 'Choisir cette offre',
    featured: true,
  },
  {
    name: 'Studio',
    price: '[PRIX]',
    features: ["Comptes et membres d'équipe [X]", 'Rapports exportables', 'Support prioritaire'],
    cta: 'Nous contacter',
    featured: false,
  },
]
</script>

<template>
  <section id="tarifs" class="container-page flex flex-col gap-12 py-[72px]">
    <div class="flex max-w-[680px] flex-col gap-4">
      <h2 class="text-[36px] leading-[1.08] tracking-[-0.02em] sm:text-section">
        Des tarifs qui grandissent avec vous
      </h2>
      <p class="text-lg text-ink-secondary">
        Commencez gratuitement, passez à l'offre supérieure quand votre audience décolle.
      </p>
    </div>
    <div class="flex flex-wrap items-stretch gap-5">
      <article
        v-for="plan in plans"
        :key="plan.name"
        class="flex flex-[1_1_300px] flex-col gap-5 rounded-card p-8"
        :class="plan.featured ? 'bg-primary text-white' : 'border border-line bg-card'"
      >
        <h3 class="font-sans text-lg font-semibold" :class="plan.featured && 'text-white'">
          {{ plan.name }}
        </h3>
        <p class="font-display text-[40px] leading-tight font-extrabold">
          {{ plan.price
          }}<span
            class="font-sans text-base font-normal"
            :class="plan.featured ? 'text-white' : 'text-ink-muted'"
          >
            /mois</span
          >
        </p>
        <ul class="flex flex-col gap-2" :class="!plan.featured && 'text-ink-secondary'">
          <li v-for="feature in plan.features" :key="feature">{{ feature }}</li>
        </ul>
        <a
          href="/dashboard"
          class="btn mt-auto p-3.5"
          :class="plan.featured ? 'bg-white text-primary' : 'btn-secondary'"
        >
          {{ plan.cta }}
        </a>
      </article>
    </div>
  </section>
</template>
