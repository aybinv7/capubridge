<script setup lang="ts">
/** Where a share ends up on the computer: lit while it holds something. */
defineProps<{ icon: "folder" | "clipboard"; name: string; holds: string | null }>();
</script>

<template>
  <div class="place flex min-w-0 items-start gap-3" :class="{ 'is-lit': holds }">
    <svg
      viewBox="0 0 24 24"
      class="mt-0.5 h-[18px] w-[18px] shrink-0"
      fill="none"
      stroke="currentColor"
      stroke-width="1.6"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path
        v-if="icon === 'folder'"
        d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"
      />
      <template v-else>
        <rect x="5" y="5" width="14" height="16" rx="2" />
        <path d="M9 5V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v1M9 11h6M9 15h4" />
      </template>
    </svg>
    <span class="flex min-w-0 flex-1 justify-between gap-3 @sm:flex-col @sm:gap-0.5">
      <span class="text-[13px] leading-snug">{{ name }}</span>
      <span class="holds truncate text-[13px] leading-snug">{{ holds ?? "–" }}</span>
    </span>
  </div>
</template>

<style scoped>
.place {
  color: var(--ink-3);
  transition: color 420ms ease 120ms;
}

.holds {
  color: var(--ink-3);
  transition: color 420ms ease 120ms;
}

.is-lit {
  color: var(--ink-1);
}

.is-lit .holds {
  color: var(--accent);
}
</style>
