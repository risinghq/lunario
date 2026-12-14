<script lang="ts">
  import { almanac } from "../../almanac";
  import { calendar } from "../../calendar.svelte";
  import { offered } from "../../sky";
  import { subscription } from "../../subscription.svelte";
  import Waiting from "../../Waiting.svelte";
  import Where from "../../Where.svelte";

  const { text } = $derived(calendar);
  const isReady = $derived(calendar.status === "ready");
  const links = $derived(subscription.links);
  const pdf = $derived(almanac(calendar.year));

  /** The feed the reader last copied, or failed to copy. */
  let copied = $state<{ feed: string; isDone: boolean }>();

  async function copy(feed: string) {
    try {
      await navigator.clipboard.writeText(feed);
      copied = { feed, isDone: true };
    } catch {
      copied = { feed, isDone: false };
    }
  }
</script>

<section class="subscribe">
  <div class="section-head">
    <h1>{text.subscribeTitle}</h1>
    <p>{text.subscribeLead}</p>
  </div>

  <Where />

  {#if calendar.status === "loading" || calendar.status === "failed"}
    <Waiting />
  {:else}
    <fieldset class="topics">
      <legend>{text.choose(calendar.year)}</legend>
      {#each offered as { slug } (slug)}
        <label>
          <input
            type="checkbox"
            checked={subscription.has(slug)}
            onchange={() => subscription.toggle(slug)}
          />
          <span>{text.topics[slug as keyof typeof text.topics]}</span>
          <span class="tally">
            {isReady ? (subscription.counts.get(slug) ?? 0) : "…"}
          </span>
        </label>
      {/each}
    </fieldset>

    <p class="chosen" role="status">
      {#if !links}
        {text.chooseOne}
      {:else if isReady}
        {text.chosen(subscription.total, calendar.year)}
      {:else}
        {text.computing}
      {/if}
    </p>

    {#if links}
      <div class="ways">
        <a class="primary" href={links.google} target="_blank" rel="noreferrer"
          >Google Calendar</a
        >
        <a class="soft" href={links.apple}>Apple Calendar</a>
        <a class="soft" href={links.outlook} target="_blank" rel="noreferrer"
          >Outlook</a
        >
        <button class="soft" onclick={() => copy(links.feed)}
          >{text.copyLink}</button
        >
      </div>
      {#if copied?.feed === links.feed}
        <p class="copied" role="status">
          {copied.isDone ? text.copied : text.copyByHand}
          {#if !copied.isDone}<code>{links.feed}</code>{/if}
        </p>
      {/if}
      <p class="ways-note">{text.subscribeNote}</p>

      <ul class="files">
        <li>
          <a href={links.feed} download="lunario.ics">{text.file}</a>
          <span>{text.fileNote}</span>
        </li>
        {#if pdf}
          <li>
            <a href={pdf} download>{text.almanac(calendar.year)}</a>
            <span>{text.almanacNote}</span>
          </li>
        {/if}
      </ul>
    {/if}
  {/if}
</section>
