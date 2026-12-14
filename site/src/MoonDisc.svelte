<script lang="ts">
  let { age, south }: { age: number; south: boolean } = $props();

  const RADIUS = 7;
  const isWaxing = $derived(age < 180);
  const terminator = $derived(
    Math.abs(Math.cos((age * Math.PI) / 180)) * RADIUS,
  );
  const isCrescent = $derived(Math.cos((age * Math.PI) / 180) > 0);
  /** The south sees the Moon upside down. */
  const side = $derived(isWaxing === south ? -1 : 1);
</script>

<svg class="moon-disc" viewBox="-8 -8 16 16" aria-hidden="true">
  <circle r={RADIUS} />
  <path
    transform="scale({side} 1)"
    d="M0 {-RADIUS}A{RADIUS} {RADIUS} 0 0 1 0 {RADIUS}A{terminator} {RADIUS} 0 0 {isCrescent
      ? 0
      : 1} 0 {-RADIUS}Z"
  />
</svg>
