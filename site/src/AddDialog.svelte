<script lang="ts">
  import { almanac, download } from "./actions";
  import { adding } from "./adding.svelte";
  import { calendar } from "./calendar.svelte";

  const PRIVACY = "https://rising.sh/privacy/";

  let dialog = $state<HTMLDialogElement>();

  const text = $derived(calendar.text);
  const step = $derived(adding.step);
  const pdf = $derived(almanac(calendar.year));
  const place = $derived(calendar.place?.name[calendar.lang] ?? "…");

  $effect(() => {
    if (adding.open) dialog?.showModal();
    else dialog?.close();
  });
</script>

<dialog
  class="adding"
  bind:this={dialog}
  aria-labelledby="adding-title"
  closedby="any"
  onclose={() => (adding.open = false)}
>
  <div class="adding-head">
    <h2 id="adding-title">{text.add}</h2>
    <button class="quiet" onclick={() => (adding.open = false)}
      >{text.close}</button
    >
  </div>

  {#if step.at === "added"}
    <p role="status">{text.added(step.count, step.name)}</p>
    <a class="primary" href={step.link} target="_blank" rel="noopener"
      >{text.openGoogle}</a
    >
  {:else}
    <p>{text.addSummary(calendar.shown.length, calendar.year, place)}</p>

    <div class="adding-way">
      {#if step.at === "adding"}
        <p role="status">{text.addingEvents(step.done, step.total)}</p>
        <progress value={step.done} max={step.total}></progress>
      {:else}
        <!-- svelte-ignore a11y_autofocus -->
        <button
          class="primary"
          autofocus
          disabled={adding.isBusy}
          onclick={() => adding.toGoogle()}
          >{step.at === "signing" ? text.waiting : text.toGoogle}</button
        >
        {#if step.at === "failed"}
          <p class="adding-failed" role="alert">{text.addFailed[step.why]}</p>
        {/if}
        <p class="adding-note">
          {text.googleNote}
          <a href={PRIVACY} target="_blank" rel="noopener">{text.privacy}</a>
        </p>
      {/if}
    </div>

    <div class="adding-way">
      <button class="soft" onclick={download}>{text.file}</button>
      <p class="adding-note">{text.fileNote}</p>
    </div>
  {/if}

  {#if pdf}
    <div class="adding-way">
      <a class="soft" href={pdf} download>{text.almanac(calendar.year)}</a>
      <p class="adding-note">{text.almanacNote}</p>
    </div>
  {/if}
</dialog>
