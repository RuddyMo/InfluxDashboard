<script setup lang="ts">
import SiteHeader from '@/components/vitrine/SiteHeader.vue'
import HeroSection from '@/components/vitrine/HeroSection.vue'
import NetworksBand from '@/components/vitrine/NetworksBand.vue'
import FeaturesSection from '@/components/vitrine/FeaturesSection.vue'
import StepsSection from '@/components/vitrine/StepsSection.vue'
import PricingSection from '@/components/vitrine/PricingSection.vue'
import FinalCta from '@/components/vitrine/FinalCta.vue'
import SiteFooter from '@/components/vitrine/SiteFooter.vue'
</script>

<template>
  <div class="min-h-screen bg-vitrine">
    <SiteHeader />
    <main>
      <HeroSection />
      <NetworksBand />
      <FeaturesSection />
      <StepsSection />
      <PricingSection />
      <FinalCta />
    </main>
    <SiteFooter />
  </div>
</template>
