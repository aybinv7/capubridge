<script setup lang="ts">
import GetPhoneApp from "@/components/phone/GetPhoneApp.vue";
import ShareStage from "@/components/phone/ShareStage.vue";
import LayeredCard from "@/components/ui/LayeredCard.vue";
import RevealOnScroll from "@/components/ui/RevealOnScroll.vue";
import SectionHeader from "@/components/ui/SectionHeader.vue";
</script>

<template>
  <section
    id="phone"
    class="relative mx-auto max-w-[1360px] scroll-mt-20 px-5 py-16 md:px-8 md:py-24"
  >
    <SectionHeader
      index="05"
      eyebrow="Phone app"
      title="Share from your phone, straight to your computer."
      lede="Capubridge for Android sits in the share menu. Pictures, files, links and text go both ways over your Wi-Fi, with no cable and no debugging."
    />

    <RevealOnScroll :distance="24" class="mt-14">
      <LayeredCard>
        <ShareStage />
      </LayeredCard>
    </RevealOnScroll>

    <GetPhoneApp class="mt-16 md:mt-20" />
  </section>
</template>
