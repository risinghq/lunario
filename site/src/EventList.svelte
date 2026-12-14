<script lang="ts">
  import { canDownload, download, reveal } from "./actions";
  import { calendar } from "./calendar.svelte";
  import { categories, categoryOf, isDateOnly, type Event } from "./events";
  import { dayIn, monthName, time, weekday } from "./format";
  import Glyph from "./Glyph.svelte";
  import { hours } from "./text";

  let tabs = $state<HTMLElement>();

  const zone = $derived(calendar.place?.zone ?? "UTC");
  const { text } = $derived(calendar);

  function monthOf(event: Event) {
    const { year, month } = dayIn(event.at, zone);
    return { key: `${year}-${month}`, year, month };
  }

  const months = $derived.by(() => {
    const groups: {
      key: string;
      name: string;
      short: string;
      events: Event[];
    }[] = [];
    for (const event of calendar.shown) {
      const { key, year, month } = monthOf(event);
      if (groups.at(-1)?.key !== key) {
        // A year begins and ends at Greenwich.
        const suffix = year === calendar.year ? "" : ` ${year}`;
        groups.push({
          key,
          name: monthName(month, calendar.lang) + suffix,
          short: monthName(month, calendar.lang, "short") + suffix,
          events: [],
        });
      }
      groups.at(-1)!.events.push(event);
    }
    return groups;
  });

  // Follows the selected event until the reader opens another month.
  const selectedKey = $derived(
    calendar.selected && monthOf(calendar.selected).key,
  );
  let opened = $derived(selectedKey);
  const current = $derived(
    months.find(({ key }) => key === opened) ?? months[0],
  );

  function seen(event: Event): string {
    const { place, lang } = calendar;
    const sighting = calendar.sighting(event);
    // The line is there before the answer, so the list does not jump.
    if (sighting === undefined || !place) return " ";
    if (sighting === null) return text.unseen;
    return text.seen(hours(event, sighting, place, lang));
  }

  // Only the month strip scrolls: the page stays where the reader left it.
  $effect(() => {
    void current;
    const pressed = tabs?.querySelector<HTMLElement>('[aria-pressed="true"]');
    if (!tabs || !pressed) return;
    const [button, strip] = [
      pressed.getBoundingClientRect(),
      tabs.getBoundingClientRect(),
    ];
    tabs.scrollLeft +=
      button.left + button.width / 2 - strip.left - strip.width / 2;
  });
</script>

<section class="events" id="dates">
  <div class="section-head">
    <h2>{text.eventsTitle(calendar.year)}</h2>
    <p>{text.eventsLead(calendar.place?.name[calendar.lang] ?? "…")}</p>
  </div>

  <div class="frame">
    <div class="filters">
      <div class="chips" role="group" aria-label={text.filter}>
        {#each categories as category (category)}
          <button
            class="chip"
            aria-pressed={!calendar.hidden.has(category)}
            onclick={() => calendar.toggle(category)}
          >
            <Glyph {category} />
            {text.categories[category]}
          </button>
        {/each}
      </div>
      <label class="only">
        <input type="checkbox" bind:checked={calendar.onlySeen} />
        {text.onlySeen(calendar.place?.name[calendar.lang] ?? "…")}
      </label>
    </div>

    <div class="tabbar months" role="group" bind:this={tabs}>
      {#each months as { key, name, short } (key)}
        <button
          aria-pressed={key === current?.key}
          aria-label={name}
          onclick={() => (opened = key)}>{short}</button
        >
      {/each}
    </div>

    {#if calendar.status === "failed"}
      <div class="message">
        <p>{text.failedHint}</p>
        <button class="primary" onclick={() => location.reload()}
          >{text.retry}</button
        >
      </div>
    {:else if !calendar.events.length}
      <div class="message">
        <p role="status">
          {calendar.status === "loading" ? text.loading : text.computing}
        </p>
        <progress
          aria-label={text.loading}
          value={calendar.status === "loading" ? calendar.progress : undefined}
        ></progress>
      </div>
    {:else if !current}
      <div class="message">
        <p>{text.noEvents}</p>
        <button class="soft" onclick={() => calendar.showAll()}
          >{text.showAll}</button
        >
      </div>
    {:else}
      <h3 class="month-title">{current.name}</h3>
      <ul class="rows">
        {#each current.events as event (event.id)}
          <li>
            <button
              id={event.id}
              class="row"
              aria-current={event === calendar.selected || undefined}
              onclick={() => {
                calendar.select(event);
                reveal();
              }}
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
    {/if}

    <div class="events-foot">
      <p role="status">
        {#if calendar.events.length}{text.count(calendar.shown.length)}{/if}
      </p>
      <button
        class="soft"
        disabled={!canDownload()}
        title={text.downloadNote}
        onclick={download}>{text.download}</button
      >
    </div>
  </div>
</section>
