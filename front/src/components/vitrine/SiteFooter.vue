<script setup lang="ts">
const links = [
  { label: 'Fonctionnalités', href: '#fonctions' },
  { label: 'Tarifs', href: '#tarifs' },
  { label: 'Dashboard', href: '/dashboard' },
]
</script>

<template>
  <footer class="border-t border-divider">
    <div
      class="container-page flex flex-wrap items-center justify-between gap-4 py-8 text-sm text-ink-muted"
    >
      <p>© InfluxDashboard</p>
      <nav class="flex flex-wrap gap-6">
        <a
          v-for="link in links"
          :key="link.href"
          :href="link.href"
          class="inline-flex min-h-11 items-center hover:opacity-85"
        >
          {{ link.label }}
        </a>
      </nav>
    </div>
  </footer>
</template>
