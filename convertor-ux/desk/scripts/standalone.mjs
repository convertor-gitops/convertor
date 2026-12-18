// Same production code as the preview. Embed both typefaces and preserve their licenses.
import { readFile, writeFile } from 'node:fs/promises'
import path from 'node:path'
const base = 'dist/client'
const html = await readFile(path.join(base, 'index.html'), 'utf8')
const scriptTag = html.match(/<script type="module" crossorigin src="\/([^"]+)"><\/script>/)
const cssTag = html.match(/<link rel="stylesheet" crossorigin href="\/([^"]+)">/)
if (!scriptTag || !cssTag) throw new Error('Missing the built stylesheet or entry point')
const js = await readFile(path.join(base, scriptTag[1]), 'utf8')
let css = await readFile(path.join(base, cssTag[1]), 'utf8')
for (const [token, filename] of css.matchAll(/url\(\/(assets\/[^)]+\.woff2)\)/g)) {
  const bytes = await readFile(path.join(base, filename))
  css = css.replace(token, 'url(data:font/woff2;base64,' + bytes.toString('base64') + ')')
}
if (css.includes('/assets/')) throw new Error('Unembedded asset')
const bundle = html
  .replace(scriptTag[0], '')
  .replace(cssTag[0], () => '<style>' + css + '</style>')
  .replace(
    '</body>',
    () => '<script type="module">' + js.replaceAll(/<\/script/gi, '<\\/script') + '</script>\n</body>',
  )
await writeFile('dist/Convertor 编排台面.html', bundle)
console.log('Standalone HTML:', Buffer.byteLength(bundle), 'bytes')
