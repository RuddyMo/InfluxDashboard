<script setup lang="ts">
import App from '@/components/App.vue'

const links = [
  { label: 'Fonctionnalités', href: '#fonctions' },
  { label: 'Comment ça marche', href: '#etapes' },
  { label: 'Tarifs', href: '#tarifs' },
]
</script>

<template>
  <header class="container-page flex flex-wrap items-center justify-between gap-4 py-6">
    <App />
    <nav class="flex flex-wrap items-center gap-7 text-[15px] text-ink-secondary">
      <a
        v-for="link in links"
        :key="link.href"
        :href="link.href"
        class="inline-flex min-h-11 items-center hover:opacity-85"
      >
        {{ link.label }}
      </a>
    </nav>
    <div class="flex items-center gap-3 text-[15px]">
      <a href="/dashboard" class="btn px-[18px] text-ink">Se connecter</a>
      <a href="/dashboard" class="btn btn-primary px-5">Commencer</a>
    </div>
  </header>
</template>
