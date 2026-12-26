<script setup lang="ts">
import RevealOnScroll from "@/components/ui/RevealOnScroll.vue";
import { shareResults, shareWays } from "@/data/shareDirections";
</script>

<template>
  <div>
    <RevealOnScroll :distance="24">
      <h3
        class="font-[var(--font-display)] text-[clamp(1.9rem,4.4vw,4rem)] font-semibold leading-[1.02] tracking-[-0.032em] text-[var(--ink-0)]"
      >
        <span class="block">Both ways, over your own Wi-Fi.</span>
        <span class="block text-[var(--ink-2)]">No cable, no debugging.</span>
      </h3>
    </RevealOnScroll>

    <RevealOnScroll :distance="24" :delay="80" class="mt-12 md:mt-20">
      <div class="hidden grid-cols-[minmax(0,0.8fr)_repeat(2,minmax(0,1fr))] gap-x-10 md:grid">
        <div />
        <div v-for="way in shareWays" :key="way.id" class="pb-8">
          <p class="text-[17px] font-semibold tracking-[-0.01em] text-[var(--ink-0)]">
            {{ way.title }}
          </p>
          <p class="mt-1.5 text-[15px] leading-[1.6] text-[var(--ink-2)]">{{ way.how }}</p>
        </div>
      </div>

      <dl>
        <div
          v-for="result in shareResults"
          :key="result.what"
          class="grid gap-x-10 gap-y-5 border-t border-[var(--rule)] py-7 md:grid-cols-[minmax(0,0.8fr)_repeat(2,minmax(0,1fr))] md:items-baseline md:py-9"
        >
          <dt
            class="font-[var(--font-display)] text-[26px] font-semibold leading-[1.1] tracking-[-0.025em] text-[var(--ink-0)] md:text-[32px]"
          >
            {{ result.what }}
          </dt>
          <dd
            v-for="way in shareWays"
            :key="way.id"
            class="max-w-[34ch] text-[15px] leading-[1.6] text-[var(--ink-1)] md:text-[16px]"
          >
            <span class="block text-[13px] text-[var(--ink-2)] md:sr-only">{{ way.title }}</span>
            {{ result.arrives[way.id] }}
          </dd>
        </div>
      </dl>
    </RevealOnScroll>
  </div>
</template>
