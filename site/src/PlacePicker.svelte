<script lang="ts">
  import "@risinghq/ui/theme/field.css";
  import "@risinghq/ui/theme/input.css";
  import "@risinghq/ui/theme/popover.css";
  import { calendar } from "./calendar.svelte";
  import { countryOf, search, type Place } from "./place";

  let isOpen = $state(false);
  let query = $state("");
  let active = $state(0);

  const full = (place: Place) =>
    `${place.name[calendar.lang]}, ${countryOf(place, calendar.lang)}`;

  const current = $derived(calendar.place ? full(calendar.place) : "");
  const found = $derived(isOpen ? search(calendar.places, query) : []);

  function open(event: FocusEvent & { currentTarget: HTMLInputElement }) {
    query = "";
    active = 0;
    isOpen = true;
    event.currentTarget.select();
  }

  function choose(place: Place, input?: HTMLElement) {
    calendar.choose(place);
    isOpen = false;
    input?.blur();
  }

  function steer(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const chosen = found[active];
    switch (event.key) {
      case "ArrowDown":
        isOpen = true;
        active = Math.min(active + 1, found.length - 1);
        break;
      case "ArrowUp":
        active = Math.max(active - 1, 0);
        break;
      case "Enter":
        if (chosen) choose(chosen, input);
        break;
      case "Escape":
        isOpen = false;
        input.blur();
        break;
      default:
        return;
    }
    event.preventDefault();
  }
</script>

<div class="place" data-slot="field">
  <label data-slot="field-label" for="place">{calendar.text.place}</label>
  <input
    id="place"
    data-slot="input"
    type="text"
    role="combobox"
    autocomplete="off"
    spellcheck="false"
    placeholder={calendar.text.searchPlace}
    aria-expanded={isOpen}
    aria-controls="places"
    aria-autocomplete="list"
    aria-activedescendant={isOpen && found.length
      ? `place-${active}`
      : undefined}
    disabled={!calendar.place}
    value={isOpen && query ? query : current}
    onfocus={open}
    oninput={(event) => {
      query = event.currentTarget.value;
      isOpen = true;
      active = 0;
    }}
    onkeydown={steer}
    onblur={(event) => {
      isOpen = false;
      event.currentTarget.value = current;
    }}
  />
  {#if isOpen}
    <div class="places" data-slot="popover-content">
      <ul id="places" role="listbox" aria-label={calendar.text.place}>
        {#each found as place, index (place)}
          <!-- The input keeps the focus and steers the list with its keys. -->
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <li
            id="place-{index}"
            role="option"
            aria-selected={index === active}
            onpointerdown={(event) => event.preventDefault()}
            onpointermove={() => (active = index)}
            onclick={() => {
              choose(place);
              (document.activeElement as HTMLElement | null)?.blur();
            }}
          >
            {place.name[calendar.lang]}
            <span>{countryOf(place, calendar.lang)}</span>
          </li>
        {/each}
      </ul>
      {#if !found.length}<p>{calendar.text.noPlace}</p>{/if}
    </div>
  {/if}
</div>
