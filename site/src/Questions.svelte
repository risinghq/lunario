<script lang="ts">
  import { calendar } from "./calendar.svelte";

  const PAPER = "https://doi.org/10.15381/rif.29i1.31971";
  const METHOD =
    "https://github.com/risinghq/lunario/blob/master/docs/method.md";

  const { text } = $derived(calendar);
</script>

<section class="questions" id="questions">
  <div class="section-head">
    <h2>{text.questionsTitle}</h2>
  </div>
  <div class="questions-list">
    {#each text.questions as [question, answer] (question)}
      <details name="question">
        <summary>{question}</summary>
        <p>{answer}</p>
      </details>
    {/each}
  </div>
  <p class="credits">
    {text.method}
    <a href={PAPER}>Vera Cervantes, Fabián Vásquez, Gonzales Quevedo (2026)</a>.
    <a href={METHOD}>{text.methodLink}</a>. {text.eclipseCredit}
    {text.mapCredit}
  </p>
</section>
