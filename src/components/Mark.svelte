<script lang="ts">
  import icon from '../../src-tauri/icons/icon.svg';
  let { size }: { size: number } = $props();
</script>

<img src={icon} alt="" width={size} height={size} />
