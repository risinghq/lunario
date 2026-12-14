<script lang="ts">
  import { canAdd } from "../actions";
  import { adding } from "../adding.svelte";
  import { calendar } from "../calendar.svelte";
  import EventRow from "../EventRow.svelte";
  import Hero from "../Hero.svelte";
  import Waiting from "../Waiting.svelte";

  const SOONEST = 6;

  const { text } = $derived(calendar);
  const soonest = $derived(calendar.coming.slice(0, SOONEST));
  const isWaiting = $derived(
    calendar.status === "failed" ||
      (!soonest.length && calendar.status !== "ready"),
  );
</script>

<Hero />

{#if isWaiting}
  <Waiting />
{:else}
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

  <section class="close">
    <h2>{text.closeTitle}</h2>
    <p>{text.closeLead}</p>
    <button class="primary" disabled={!canAdd()} onclick={() => adding.show()}
      >{text.add}</button
    >
  </section>
{/if}
