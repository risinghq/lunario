<script lang="ts">
  import { calendar } from "./calendar.svelte";
  import { categoryOf, isDateOnly, type Event } from "./events";
  import { dayIn, monthName, time, weekday } from "./format";
  import Glyph from "./Glyph.svelte";
  import { calendarFile } from "./ics";
  import { hours } from "./text";

  let list: HTMLElement;

  const zone = $derived(calendar.place?.zone ?? "UTC");
  const { text } = $derived(calendar);

  const months = $derived.by(() => {
    const groups: { key: string; name: string; events: Event[] }[] = [];
    for (const event of calendar.shown) {
      const { year, month } = dayIn(event.at, zone);
      const key = `${year}-${month}`;
      if (groups.at(-1)?.key !== key) {
        const name = monthName(month, calendar.lang);
        // A year begins and ends at Greenwich.
        const isOther = year !== calendar.year;
        groups.push({ key, name: isOther ? `${name} ${year}` : name, events: [] });
      }
      groups.at(-1)!.events.push(event);
    }
    return groups;
  });

  function seen(event: Event): string {
    const { place, lang } = calendar;
    const sighting = calendar.sighting(event);
    // The line is there before the answer, so the list does not jump.
    if (sighting === undefined || !place) return "\u00a0";
    if (sighting === null) return text.unseen;
    return text.seen(hours(event, sighting, place, lang));
  }

  function download() {
    const { place, lang, year } = calendar;
    if (!place) return;
    const entries = calendar.shown.map((event) => ({
      event,
      sighting: isDateOnly(event) ? null : (calendar.sighting(event) ?? null),
    }));
    const file = new Blob([calendarFile(entries, place, lang)], {
      type: "text/calendar",
    });
    const link = document.createElement("a");
    link.href = URL.createObjectURL(file);
    link.download = `lunario-${year}.ics`;
    link.click();
    URL.revokeObjectURL(link.href);
  }

  // Only the list scrolls: the page stays where the reader left it.
  $effect(() => {
    const id = calendar.selected?.id;
    void months;
    void calendar.status;
    const row = id && document.getElementById(id);
    if (!row) return;
    const [box, around] = [
      row.getBoundingClientRect(),
      list.getBoundingClientRect(),
    ];
    if (box.top > around.top + box.height && box.bottom < around.bottom) return;
    list.scrollTop += box.top - around.top - around.height / 3;
  });
</script>

<section class="events">
  <div class="events-head">
    <p role="status">
      {#if calendar.status === "failed"}
        {text.failed}
      {:else if calendar.events.length}
        {text.count(calendar.shown.length)}
      {:else if calendar.status === "loading"}
        {text.loading}
      {:else}
        {text.computing}
      {/if}
    </p>
    <button
      data-slot="button"
      disabled={calendar.status !== "ready" || !calendar.shown.length}
      title={text.downloadNote}
      onclick={download}
    >
      {text.download}
    </button>
  </div>

  <div class="list" bind:this={list}>
    {#if calendar.status === "failed"}
      <div class="message">
        <p>{text.failedHint}</p>
        <button
          data-slot="button"
          data-variant="primary"
          onclick={() => location.reload()}>{text.retry}</button
        >
      </div>
    {:else if !calendar.events.length}
      <div class="message">
        <progress
          aria-label={text.loading}
          value={calendar.status === "loading" ? calendar.progress : undefined}
        ></progress>
      </div>
    {:else if !calendar.shown.length}
      <div class="message">
        <p>{text.noEvents}</p>
        <button data-slot="button" onclick={() => calendar.showAll()}
          >{text.showAll}</button
        >
      </div>
    {/if}

    {#each months as { key, name, events } (key)}
      <h2>{name}</h2>
      <ul class="rows">
        {#each events as event (event.id)}
          <li>
            <button
              id={event.id}
              class="row"
              aria-current={event === calendar.selected || undefined}
              onclick={() => calendar.select(event)}
            >
              <span class="row-day">
                <b>{dayIn(event.at, zone).day}</b>
                <span>{weekday(event.at, calendar.lang, zone)}</span>
              </span>
              <span class="row-title">
                {event.title[calendar.lang]}
                {#if !isDateOnly(event)}<small>{seen(event)}</small>{/if}
              </span>
              <span class="row-time">
                {time(event.at, calendar.lang, zone)}
                <Glyph category={categoryOf(event)} />
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/each}
  </div>
</section>
