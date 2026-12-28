// Builds options.html (designs and first icons) and icons.html (second round of icons). All data is fictional.
// Usage: node .design/build.mjs [folder with the PNG icons of the other apps]
import { readFileSync as read, writeFileSync, readdirSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
const here = dirname(fileURLToPath(import.meta.url))
const lucide = join(here, '../../clean-vlv/node_modules/@lucide/svelte/dist/icons')
const names = { back: 'hard-drive-upload', restore: 'rotate-ccw-clock', list: 'archive', gear: 'settings-2', nas: 'server', mac: 'laptop', code: 'code-xml', photo: 'image', doc: 'file-text', bot: 'bot', web: 'globe', desk: 'monitor', music: 'headphones', conf: 'sliders-horizontal', key: 'key-round', check: 'check', arrow: 'arrow-right', right: 'chevron-right', x: 'x', folder: 'folder-open', shield: 'shield-check' }
const icons = Object.fromEntries(Object.entries(names).map(([k, n]) => {
  const src = read(join(lucide, `${n}.svelte`), 'utf8')
  const { node } = JSON.parse(src.match(/__iconData = (\{.*\});/)[1])
  return [k, node.map(([t, a]) => `<${t} ${Object.entries(a).map(([x, y]) => `${x}="${y}"`).join(' ')}/>`).join('')]
}))
const drawings = folder => readdirSync(join(here, folder)).filter(f => f.endsWith('.svg')).sort().map(f => read(join(here, folder, f), 'utf8').replace(/ width="1024" height="1024">/, '>'))
const fam = process.argv[2] ? readdirSync(process.argv[2]).filter(f => f.endsWith('.png')).map(f => `data:image/png;base64,${read(join(process.argv[2], f)).toString('base64')}`) : []
const page = (template, folder, out) => writeFileSync(join(here, out), read(join(here, template), 'utf8')
  .replace('/*DATA*/', () => `const ICONS=${JSON.stringify(icons)},MARKS=${JSON.stringify(drawings(folder))},FAMILY=${JSON.stringify(fam)}`))
page('template.html', 'icons/round-1', 'options.html')
page('icons.template.html', 'icons', 'icons.html')
