import { readFile, writeFile } from 'node:fs/promises'
const read = (filename, enc = 'utf8') => readFile('dist/client/' + filename, enc)
const html = await read('index.html')
const script = html.match(/<script type="module" crossorigin src="\/([^"]+)"><\/script>/)
const style = html.match(/<link rel="stylesheet" crossorigin href="\/([^"]+)">/)
if (!script || !style) throw Error('Missing entry point')
const js = await read(script[1])
let css = await read(style[1])
for (const [raw, font] of css.matchAll(/url\(\/(assets\/[^)]+\.woff2)\)/g)) {
  css = css.replace(raw, 'url(data:font/woff2;base64,' + (await read(font, 'base64')) + ')')
}
if (css.includes('/assets/')) throw Error('Unresolved visual dependency')
const notices = []
for (const lib of [
  '@fontsource-variable/manrope',
  'lucide-react',
  'react-icons',
  'ipaddr.js',
  'react',
  'react-dom',
  'scheduler',
]) {
  const text = await readFile('node_modules/' + lib + '/LICENSE', 'utf8')
  notices.push(lib + '\n' + text)
}
const out = html
  .replace(script[0], '')
  .replace(style[0], () => '<style>' + css + '</style>')
  .replace(
    '</body>',
    () => '<script type="module">' + js.replaceAll(/<\/script/gi, '<\\/script') + '</script></body>',
  )
  .replace('<head>', () => '<head>\n<!--\n' + notices.join('\n').replaceAll('-->', '-- >') + '\n-->\n')
await writeFile('dist/Convertor 规则列表.html', out)
console.log('Standalone', Buffer.byteLength(out), 'bytes')

