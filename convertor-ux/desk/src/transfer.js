import { clients, district, sampleNodes } from './desk.js'

// This prototype never contacts a subscription service. Only sample descriptors
// and node display information are needed to replay an edit on the local desk.
export function importNodes(input) {
  let text = input.trim()
  if (text && /^[a-zA-Z0-9+/=\s]+$/.test(text)) {
    try {
      text = new TextDecoder().decode(fromB64(text))
    } catch {
      return []
    }
  }
  const nodes = []
  function add(name, protocol) {
    name = name?.trim()
    if (name)
      nodes.push({ name, protocol: protocol?.toUpperCase(), region: district(name), tags: ['自建'] })
  }
  const section = text.match(/^\[Proxy\][^\n]*\n([\s\S]*?)(?=^\[|(?![\s\S]))/im)?.[1]
  const yaml = text.match(/^proxies:[^\n]*\n([\s\S]*?)(?=^[^\s#-]|(?![\s\S]))/m)?.[1]
  if (yaml) {
    for (const line of yaml.split(/^\s*-\s+/m)) {
      const name = line.match(/(?:^|[\s{,])name:\s*(?:"([^"]*)"|'([^']*)'|([^,}\n]+))/i)
      if (name) add(name[1] || name[2] || name[3], line.match(/\btype:\s*['"]?([\w-]+)/)?.[1])
    }
  } else {
    for (const line of (section || text).split(/\r?\n|\s+(?=[a-z0-9]+:\/\/)/i)) {
      const match = line
        .trim()
        .match(
          /^(ss|ssr|vmess|vless|trojan|hysteria2?|hy2|tuic|anytls|socks5?|snell):\/\/([^#]+)(?:#(.*))?$/i,
        )
      if (match) {
        let name = match[3]
        if (name)
          try {
            name = decodeURIComponent(name)
          } catch {
            /* leave literal name */
          }
        add(name || match[1].toUpperCase() + ' ' + (nodes.length + 1), match[1])
      } else {
        const m = line.match(
          /^\s*([^#;=]+?)\s*=\s*(ss|ssr|vmess|vless|trojan|snell|https?|socks5(?:-tls)?|hysteria2?|tuic(?:-v5)?|anytls|wireguard|ssh)\s*(?:,|$)/i,
        )
        if (m) add(m[1], m[2])
      }
    }
  }
  return nodes
}
export function sampleSource(value, doc) {
  let url
  try {
    url = new URL(value)
  } catch {
    return
  }
  if (!['http:', 'https:'].includes(url.protocol) || !url.hostname) return
  return { name: url.hostname, nodes: sampleNodes(!!doc.sources.length), sample: true }
}

function fromB64(text) {
  return Uint8Array.from(atob(text.replaceAll('-', '+').replaceAll('_', '/').replace(/\s/g, '')), (c) =>
    c.charCodeAt(0),
  )
}
function toB64(text) {
  const bytes = new TextEncoder().encode(text)
  let binary = ''
  for (const b of bytes) binary += String.fromCharCode(b)
  return btoa(binary).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '')
}

export function localLink(base, doc, client) {
  const sources = doc.sources.map((s) => {
    if (s.id === 'primary' || s.id === 'backup' || s.sample)
      return { id: s.id, name: s.name, sample: true, backup: s.nodes.length === 19 }
    return {
      id: s.id,
      name: s.name,
      nodes: s.nodes.map(({ name, protocol, tags, region }) => ({ name, protocol, tags, region })),
    }
  })
  return base.split('#')[0] + '#desk=' + toB64(JSON.stringify({ doc: { ...doc, sources }, client }))
}
export function fromLink(hash) {
  if (!hash?.startsWith('#desk=')) return null
  try {
    const { doc, client } = JSON.parse(new TextDecoder().decode(fromB64(hash.slice(6))))
    if (
      !clients.includes(client) ||
      !Array.isArray(doc.groups) ||
      !Array.isArray(doc.rules) ||
      !Array.isArray(doc.sources) ||
      doc.rules.at(-1)?.id !== 'rest'
    )
      return null
    for (const s of doc.sources) {
      if (s.sample) s.nodes = sampleNodes(s.backup)
      if (!Array.isArray(s.nodes)) return null
    }
    return { doc, client }
  } catch {
    return null
  }
}
