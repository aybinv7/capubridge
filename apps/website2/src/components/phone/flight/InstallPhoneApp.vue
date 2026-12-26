<script setup lang="ts">
import PlatformIcon from "@/components/PlatformIcon.vue";
import PhoneAppQr from "@/components/phone/PhoneAppQr.vue";
import RevealOnScroll from "@/components/ui/RevealOnScroll.vue";
import ThreadButton from "@/components/ui/ThreadButton.vue";
import { phoneAppFacts, phoneAppSteps } from "@/data/phoneApp";
import { PHONE_APP_URL } from "@/data/site";
</script>

<template>
  <div>
    <div
      class="grid items-center gap-12 md:grid-cols-[minmax(0,1fr)_minmax(15rem,24rem)] lg:gap-24"
    >
      <RevealOnScroll :distance="24">
        <h3
          class="max-w-[14ch] font-[var(--font-display)] text-[clamp(1.9rem,4.4vw,4rem)] font-semibold leading-[1.02] tracking-[-0.032em] text-[var(--ink-0)]"
        >
          Put it on your phone.
        </h3>
        <p class="mt-5 hidden max-w-[40ch] text-[17px] leading-[1.6] text-[var(--ink-1)] md:block">
          Point your camera at the code, or
          <a
            :href="PHONE_APP_URL"
            class="text-[var(--ink-0)] underline decoration-[var(--accent)] underline-offset-4 transition-colors hover:text-[var(--accent)]"
            >download the app here</a
          >. It is free and smaller than 1 MB.
        </p>

        <div class="mt-7 md:hidden">
          <ThreadButton
            variant="primary"
            :href="PHONE_APP_URL"
            accent="#141112"
            class="w-full justify-center"
          >
            <PlatformIcon platform="android" class="h-[18px] w-[18px]" />
            Download for Android
          </ThreadButton>
          <p class="mt-3 text-center text-[14px] text-[var(--ink-2)]">Free, smaller than 1 MB.</p>
        </div>

        <ol class="mt-10 space-y-7 md:mt-14">
          <li v-for="step in phoneAppSteps" :key="step.title" class="max-w-[52ch]">
            <h4 class="text-[18px] font-semibold tracking-[-0.012em] text-[var(--ink-0)]">
              {{ step.title }}
            </h4>
            <p class="mt-1.5 text-[15px] leading-[1.65] text-[var(--ink-2)]">{{ step.body }}</p>
          </li>
        </ol>
      </RevealOnScroll>

      <RevealOnScroll :distance="32" :delay="100" class="hidden md:block">
        <div class="code rounded-[1.75rem] bg-white p-5 lg:p-7">
          <PhoneAppQr class="w-full" />
        </div>
      </RevealOnScroll>
    </div>

    <dl class="mt-14 grid gap-x-10 gap-y-6 sm:grid-cols-2 md:mt-24 lg:grid-cols-4">
      <div v-for="fact in phoneAppFacts" :key="fact.label">
        <dt class="text-[14px] font-medium text-[var(--ink-0)]">{{ fact.label }}</dt>
        <dd class="mt-1.5 max-w-[36ch] text-[14px] leading-[1.6] text-[var(--ink-2)]">
          {{ fact.value }}
        </dd>
      </div>
    </dl>
  </div>
</template>

<style scoped>
.code {
  box-shadow:
    0 0 0 1px rgb(255 255 255 / 0.2),
    0 90px 140px -50px rgb(255 226 208 / 0.34),
    0 30px 60px -30px rgb(255 226 208 / 0.3);
}
</style>
