<script lang="ts">
  import { Bot, CodeXml, FileText, Folder, Globe, Headphones, Image, KeyRound, KeySquare, Lock, Monitor, SlidersHorizontal } from '@lucide/svelte';
  import type { Known, Section } from '../lib/types';

  let { of }: { of: Section } = $props();
  const icons = { claude: Bot, ssh: KeyRound, gpg: Lock, tauri: KeySquare, desktop: Monitor, brave: Globe, pictures: Image, documents: FileText, music: Headphones, sites: CodeXml, home: SlidersHorizontal };
  const Icon = $derived(of.startsWith('own:') ? Folder : icons[of as Known]);
</script>

<Icon size={18} />
