<!-- What a list shows while the year is not there: the progress, or the failure. -->
<script lang="ts">
  import { calendar } from "./calendar.svelte";

  const { text } = $derived(calendar);
</script>

<div class="message">
  {#if calendar.status === "failed"}
    <p>{text.failedHint}</p>
    <button class="primary" onclick={() => location.reload()}
      >{text.retry}</button
    >
  {:else}
    <p role="status">
      {calendar.status === "loading" ? text.loading : text.computing}
    </p>
    <progress
      aria-label={text.loading}
      value={calendar.status === "loading" ? calendar.progress : undefined}
    ></progress>
  {/if}
</div>
