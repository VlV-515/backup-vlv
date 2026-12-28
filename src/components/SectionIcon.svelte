<script lang="ts">
  import { Bot, CodeXml, FileText, Globe, Headphones, Image, KeyRound, Lock, Monitor, SlidersHorizontal } from '@lucide/svelte';
  import type { Section } from '../lib/types';

  let { of }: { of: Section } = $props();
  const icons = { claude: Bot, ssh: KeyRound, gpg: Lock, desktop: Monitor, brave: Globe, pictures: Image, documents: FileText, music: Headphones, sites: CodeXml, home: SlidersHorizontal };
  const Icon = $derived(icons[of]);
</script>

<Icon size={18} />
