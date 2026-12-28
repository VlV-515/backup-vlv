<script lang="ts" generics="T extends string | number">
  interface Props {
    label: string;
    value: T;
    options: { value: T; label: string }[];
    onchange: (value: T) => unknown;
  }
  let { label, value, options, onchange }: Props = $props();
</script>

<div class="group" role="group" aria-label={label}>
  {#each options as option (option.value)}
    <button type="button" aria-pressed={option.value === value} onclick={() => onchange(option.value)}>{option.label}</button>
  {/each}
</div>

<style>
  .group { display: flex; flex: none; padding: 3px; border-radius: 10px; background: var(--raised); }
  button { height: 34px; padding: 0 16px; font-weight: 550; white-space: nowrap; }
  button[aria-pressed='true'] { background: var(--pressed); }
</style>
