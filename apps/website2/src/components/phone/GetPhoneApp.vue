<script setup lang="ts">
import PlatformIcon from "@/components/PlatformIcon.vue";
import ThreadButton from "@/components/ui/ThreadButton.vue";
import { phoneAppFacts, phoneAppSteps } from "@/data/phoneShare";
import { PHONE_APP_URL } from "@/data/site";
import PhoneAppQr from "./PhoneAppQr.vue";
</script>

<template>
  <div class="grid gap-12 md:grid-cols-[13rem_minmax(0,1fr)] md:gap-14 lg:gap-20">
    <div>
      <div class="hidden md:block">
        <PhoneAppQr class="w-full" />
        <p class="mt-4 text-[14px] leading-[1.6] text-[var(--ink-1)]">
          Scan it with your phone, or
          <a
            :href="PHONE_APP_URL"
            class="text-[var(--ink-0)] underline decoration-[var(--accent)] underline-offset-4 transition-colors hover:text-[var(--accent)]"
            >download the app</a
          >
          here.
        </p>
      </div>
      <div class="md:hidden">
        <ThreadButton
          variant="primary"
          :href="PHONE_APP_URL"
          accent="#141112"
          class="w-full justify-center"
        >
          <PlatformIcon platform="android" class="h-[18px] w-[18px]" />
          Download for Android
        </ThreadButton>
        <p class="mt-3 text-center text-[13px] text-[var(--ink-2)]">Free, less than 1 MB.</p>
      </div>
    </div>

    <div class="grid gap-12 lg:grid-cols-2 lg:gap-16">
      <ol class="space-y-6">
        <li v-for="step in phoneAppSteps" :key="step.title">
          <h3 class="text-[17px] font-semibold tracking-[-0.01em] text-[var(--ink-0)]">
            {{ step.title }}
          </h3>
          <p class="mt-1.5 max-w-[48ch] text-[14px] leading-[1.7] text-[var(--ink-2)]">
            {{ step.body }}
          </p>
        </li>
      </ol>

      <dl class="space-y-5">
        <div
          v-for="fact in phoneAppFacts"
          :key="fact.label"
          class="grid grid-cols-[6rem_1fr] gap-4"
        >
          <dt class="text-[14px] leading-[1.7] text-[var(--ink-0)]">{{ fact.label }}</dt>
          <dd class="max-w-[42ch] text-[14px] leading-[1.7] text-[var(--ink-2)]">
            {{ fact.value }}
          </dd>
        </div>
      </dl>
    </div>
  </div>
</template>
