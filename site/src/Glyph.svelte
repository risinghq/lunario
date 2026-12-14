<script lang="ts">
  import type { Category } from "./events";

  let { category }: { category: Category } = $props();
</script>

<svg class="glyph" viewBox="0 0 16 16" aria-hidden="true">
  {#if category === "eclipses"}
    <circle cx="8" cy="8" r="6.25" class="stroke" />
    <circle cx="8" cy="8" r="3.75" />
  {:else if category === "meteors"}
    <path class="stroke" d="M6.5 9.5 14 2M4.5 7 8.5 3M9 11.5 13 7.5" />
    <circle cx="4.25" cy="11.75" r="2.5" />
  {:else if category === "moon"}
    <path d="M10.5 1.8a6.4 6.4 0 1 0 0 12.4 7 7 0 0 1 0-12.4Z" />
  {:else if category === "encounters"}
    <circle cx="5.25" cy="9.75" r="3.75" />
    <circle cx="12" cy="4.5" r="2.25" />
  {:else if category === "planets"}
    <circle cx="8" cy="8" r="3.75" />
    <ellipse
      class="stroke"
      cx="8"
      cy="8"
      rx="7"
      ry="2.25"
      transform="rotate(-25 8 8)"
    />
  {:else}
    <circle cx="8" cy="8" r="3.25" />
    <path
      class="stroke"
      d="M8 1v2M8 13v2M1 8h2M13 8h2M3 3l1.5 1.5M11.5 11.5 13 13M13 3l-1.5 1.5M4.5 11.5 3 13"
    />
  {/if}
</svg>
