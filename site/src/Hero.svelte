<script lang="ts">
  import { goto } from "$app/navigation";
  import { calendar } from "./calendar.svelte";
  import { shortDate } from "./format";
  import Where from "./Where.svelte";

  const { text, lang } = $derived(calendar);
  const next = $derived(calendar.coming[0]);

  function open() {
    calendar.select(next!);
    void goto(calendar.href("/explore"));
  }
</script>

<section class="hero">
  <button
    class="pill"
    data-empty={!next || undefined}
    disabled={!next}
    onclick={open}
  >
    {#if next}
      <b>{text.next}</b>
      <span>{next.title[lang]}</span>
      <time>{shortDate(next.at, lang, calendar.place!.zone)}</time>
    {:else}
      {calendar.status === "failed" ? text.failed : text.computing}
    {/if}
  </button>
  <h1>{text.heroTitle(calendar.place?.name[lang])}</h1>
  <p class="hero-sub">{text.heroSub(calendar.year)}</p>

  <Where />
</section>
