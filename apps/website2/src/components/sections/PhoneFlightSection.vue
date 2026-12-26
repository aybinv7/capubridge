<script setup lang="ts">
import FlightStage from "@/components/phone/flight/FlightStage.vue";
import InstallPhoneApp from "@/components/phone/flight/InstallPhoneApp.vue";
import ShareBothWays from "@/components/phone/flight/ShareBothWays.vue";
</script>

<template>
  <section id="phone" class="relative">
    <FlightStage />
    <div
      class="mx-auto max-w-[1240px] space-y-28 px-5 pb-24 pt-20 md:space-y-44 md:px-8 md:pb-40 md:pt-32"
    >
      <ShareBothWays />
      <InstallPhoneApp />
    </div>
  </section>
</template>
