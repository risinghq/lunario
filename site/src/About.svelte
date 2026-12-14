<script lang="ts">
  import { calendar } from "./calendar.svelte";

  const PAPER = "https://doi.org/10.15381/rif.29i1.31971";
  const METHOD =
    "https://github.com/risinghq/lunario/blob/master/docs/method.md";

  const { text } = $derived(calendar);
</script>

<section class="about">
  <h1>{text.aboutTitle}</h1>
  <div class="about-rows frame">
    {#each text.questions as [question, answer] (question)}
      <section>
        <h2>{question}</h2>
        <p>{answer}</p>
      </section>
    {/each}
    <section>
      <h2>{text.sourcesTitle}</h2>
      <ul>
        <li>
          {text.method}
          <a href={PAPER}
            >Vera Cervantes, Fabián Vásquez, Gonzales Quevedo (2026)</a
          >.
        </li>
        <li><a href={METHOD}>{text.methodLink}</a></li>
        <li>{text.eclipseCredit}</li>
        <li>{text.mapCredit}</li>
      </ul>
    </section>
  </div>
</section>
