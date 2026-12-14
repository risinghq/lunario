<script lang="ts">
  import { calendar } from "../calendar.svelte";
  import EventRow from "../EventRow.svelte";
  import Explorer from "../Explorer.svelte";
  import Where from "../Where.svelte";

  const SOONEST = 6;

  const { text } = $derived(calendar);
  const soonest = $derived(calendar.coming.slice(0, SOONEST));
</script>

<div class="sky-head">
  <h1>{text.skyTitle(calendar.place?.name[calendar.lang])}</h1>
  <Where />
</div>

<Explorer />

{#if soonest.length}
  <section class="coming">
    <h2>{text.comingUp}</h2>
    <div class="frame">
      <ul class="rows">
        {#each soonest as event (event.id)}
          <li><EventRow {event} /></li>
        {/each}
      </ul>
      <div class="events-foot">
        <a class="more" href={calendar.href("/dates")}>{text.allDates}</a>
      </div>
    </div>
  </section>
{/if}
