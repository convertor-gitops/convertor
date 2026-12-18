import ipaddr from 'ipaddr.js'

// Match against the supplied context only. No DNS or network request is made.
export const matcherTypes = {
  DOMAIN: '完整域名',
  'DOMAIN-SUFFIX': '域名后缀',
  'DOMAIN-KEYWORD': '域名关键词',
  'DOMAIN-WILDCARD': '通配域名',
  'IP-CIDR': 'IPv4 网段',
  'IP-CIDR6': 'IPv6 网段',
  GEOIP: '目标国家或地区',
  'IP-ASN': '目标 ASN',
  'SRC-IP-CIDR': '来源网段',
  'DST-PORT': '目标端口',
  'SRC-PORT': '来源端口',
  NETWORK: '传输协议',
  'PROCESS-NAME': '进程名',
  'PROCESS-PATH': '进程路径',
  'USER-AGENT': 'User-Agent',
  'RULE-SET': '引用规则集',
}
export const matchHints = {
  DOMAIN: 'api.example.com',
  'DOMAIN-SUFFIX': 'example.com',
  'DOMAIN-KEYWORD': 'example',
  'DOMAIN-WILDCARD': '*.example.com',
  'IP-CIDR': '192.0.2.0/24',
  'IP-CIDR6': '2001:db8::/32',
  GEOIP: 'CN',
  'IP-ASN': 'AS64500',
  'SRC-IP-CIDR': '10.0.0.0/8',
  'DST-PORT': '443 或 8000-8080',
  'SRC-PORT': '54321',
  NETWORK: 'TCP 或 UDP',
  'PROCESS-NAME': 'Safari',
  'PROCESS-PATH': '/Applications/…',
  'USER-AGENT': 'Mozilla*',
  'RULE-SET': '选择规则集',
}
export function address(input) {
  const text = String(input || '').replace(/^\[|\]$/g, '')
  if (!ipaddr.isValid(text)) return null
  const parsed = ipaddr.parse(text)
  return parsed.kind() === 'ipv4' && !ipaddr.IPv4.isValidFourPartDecimal(text) ? null : parsed
}
export function domainOf(raw) {
  let text = raw.trim().replace(/^\*\./, '')
  if (!text || /\s|@/.test(text) || (/^[a-z]+:\/\//i.test(text) && !/^https?:/i.test(text))) return ''
  try {
    const host = new URL(text.includes('://') ? text : 'https://' + text).hostname
      .toLowerCase()
      .replace(/\.$/, '')
    if (address(host)) return ''
    return host.length <= 253 && host.split('.').every((p) => /^[a-z\d](?:[a-z\d-]{0,61}[a-z\d])?$/.test(p))
      ? host
      : ''
  } catch {
    return ''
  }
}
const validPort = (s) => /^\d{1,5}$/.test(s) && +s > 0 && +s <= 65535
const plainHost = (s) => !/[\\/?#@:*\s]/.test(s) && !!domainOf(s)
export function validServer(host) {
  if (host.startsWith('[') || host.endsWith(']'))
    return host.startsWith('[') && host.endsWith(']') && address(host)?.kind() === 'ipv6'
  return !!address(host) || plainHost(host)
}
export function validateClause(type, raw) {
  const value = raw.trim()
  if (!Object.hasOwn(matcherTypes, type) || !value) return ''
  if (type === 'DOMAIN' || type === 'DOMAIN-SUFFIX') {
    const s = type === 'DOMAIN-SUFFIX' ? value.replace(/^\*?\./, '') : value
    return plainHost(s) ? domainOf(s) : ''
  }
  if (type === 'DOMAIN-WILDCARD') return /^[\w.*?-]+$/.test(value) ? value.toLowerCase() : ''
  if (type === 'GEOIP') return /^([a-z]{2}|lan|private)$/i.test(value) ? value.toUpperCase() : ''
  if (type === 'IP-ASN') return /^(?:AS)?\d{1,10}$/i.test(value) ? value.replace(/^AS/i, '') : ''
  if (type.endsWith('-PORT')) {
    const [a, b = a, ...extra] = value.split('-')
    return !extra.length && validPort(a) && validPort(b) && +a <= +b ? value : ''
  }
  if (type.includes('CIDR')) {
    try {
      const [ip] = ipaddr.parseCIDR(value)
      if (!address(value.split('/')[0])) return ''
      if ((type === 'IP-CIDR6' && ip.kind() !== 'ipv6') || (type === 'IP-CIDR' && ip.kind() !== 'ipv4'))
        return ''
      return value
    } catch {
      return ''
    }
  }
  if (type === 'NETWORK') return /^(tcp|udp)$/i.test(value) ? value.toUpperCase() : ''
  return value
}

// Rule files are references, never hostnames to match against the request.
export function ruleSource(type, input) {
  const value = typeof input === 'string' ? input.trim() : ''
  if (!value || /[\u0000-\u001f]/.test(value)) return null
  if (type === 'url') {
    if (!/^https?:\/\/[^\s/\\]/i.test(value) || /[\s\\]/.test(value) || !URL.canParse(value)) return null
  } else if (type === 'path') {
    if (/^[a-z][a-z\d+.-]*:/i.test(value) && !/^[a-z]:[\\/]/i.test(value)) return null
    if (!value.split(/[\\/]/).at(-1) || /(^|[\\/])\.{1,2}$/.test(value)) return null
  } else return null
  return { type, value }
}

export function domainList(domains, input) {
  const added = input
    .trim()
    .split(/[\s,，]+/)
    .filter(Boolean)
  const values = [...domains, ...added].map((d) => validateClause('DOMAIN-SUFFIX', d))
  return values.includes('') ? null : [...new Set(values)]
}

export function parseRequest(raw, info = {}) {
  const text = raw.trim()
  if (!text || /[\s]/.test(text)) throw Error('请输入域名、URL 或 IP 地址')
  const literal = address(text)
  const scheme = /^([a-z][a-z\d+.-]*):\/\//i.exec(text)?.[1]?.toLowerCase()
  const defaultPort = { http: 80, https: 443, ws: 80, wss: 443, ftp: 21, ssh: 22 }[scheme]
  let host = '',
    ip = literal,
    port = ''
  if (!ip) {
    let url
    try {
      url = new URL(scheme ? text : 'https://' + text)
    } catch {
      throw Error('目标格式不正确')
    }
    const authority = text.replace(/^[a-z][a-z\d+.-]*:\/\//i, '').split(/[/?#]/)[0]
    if (url.username || url.password || !authority || authority.includes('@'))
      throw Error('请移除账号密码，只填写目标地址')
    const name = url.hostname.toLowerCase().replace(/\.$/, '')
    ip = address(name)
    if (!ip) {
      host = domainOf(name)
      if (!host || !plainHost(host)) throw Error('域名无效')
    }
    port = authority.match(/:(\d+)$/)?.[1] || url.port || defaultPort || ''
  }
  if (!ip && info.ip) {
    ip = address(info.ip.trim())
    if (!ip) throw Error('解析 IP 无效')
  }
  const src = address(info.src?.trim())
  if (info.src && !src) throw Error('来源 IP 无效')
  port = info.port || port
  if ((port && !validPort(port)) || (info.sport && !validPort(info.sport)))
    throw Error('端口范围是 1–65535')
  const geo = (info.geo || '').trim().toUpperCase(),
    asn = (info.asn || '').trim().replace(/^AS/i, '')
  if (geo && !validateClause('GEOIP', geo)) throw Error('请输入两位国家或地区代码')
  if (asn && !validateClause('IP-ASN', asn)) throw Error('ASN 无效')
  const process = (info.process || '').trim()
  return {
    text,
    host,
    ip,
    src,
    geo,
    asn,
    port,
    sport: info.sport || '',
    network: info.network || '',
    process,
    basename: process.split(/[/\\]/).at(-1),
    agent: info.agent?.trim() || '',
  }
}
function glob(pattern, value) {
  const a = pattern.toLowerCase(),
    b = value.toLowerCase()
  let i = 0,
    j = 0,
    last = -1,
    restart = 0
  while (j < b.length) {
    if (a[i] === '?' || a[i] === b[j]) {
      i++
      j++
    } else if (a[i] === '*') {
      last = i++
      restart = j
    } else if (last !== -1) {
      i = last + 1
      j = ++restart
    } else return false
  }
  while (a[i] === '*') i++
  return i === a.length
}
const keyFor = {
  GEOIP: 'geo',
  'IP-ASN': 'asn',
  'IP-CIDR': 'ip',
  'IP-CIDR6': 'ip',
  'SRC-IP-CIDR': 'src',
  'SRC-PORT': 'sport',
  'DST-PORT': 'port',
  NETWORK: 'network',
  'PROCESS-NAME': 'basename',
  'PROCESS-PATH': 'process',
  'USER-AGENT': 'agent',
}
export function clauses(rule) {
  return [...rule.domains.map((value) => ({ type: 'DOMAIN-SUFFIX', value })), ...(rule.conditions || [])]
}
export function usesRule(rules, start, id, seen = new Set()) {
  if (start === id) return true
  if (seen.has(start)) return false
  seen.add(start)
  return (
    rules
      .find((r) => r.id === start)
      ?.conditions?.some((c) => c.type === 'RULE-SET' && usesRule(rules, c.value, id, seen)) || false
  )
}
function single({ type, value }, req) {
  const v = req[keyFor[type] || 'host']
  if (type === 'GEOIP' && ['LAN', 'PRIVATE'].includes(value)) {
    if (!req.ip) return null
    return ['private', 'linkLocal', 'loopback', 'uniqueLocal'].includes(req.ip.range())
  }
  if (!v) return type.startsWith('DOMAIN') && req.ip ? false : null
  switch (type) {
    case 'DOMAIN':
      return v === value
    case 'DOMAIN-SUFFIX':
      return v === value || v.endsWith('.' + value)
    case 'DOMAIN-KEYWORD':
      return v.includes(value.toLowerCase())
    case 'PROCESS-NAME':
    case 'PROCESS-PATH':
    case 'USER-AGENT':
    case 'DOMAIN-WILDCARD':
      return glob(value, v)
    case 'DST-PORT':
    case 'SRC-PORT': {
      const [lo, hi = lo] = value.split('-')
      return +v >= +lo && +v <= +hi
    }
    case 'IP-CIDR':
    case 'SRC-IP-CIDR':
    case 'IP-CIDR6': {
      const [base, prefix] = ipaddr.parseCIDR(value)
      return v.kind() === base.kind() && v.match(base, prefix)
    }
    default:
      return v === value
  }
}

function inspect(rule, req, table, seen = new Set()) {
  if (rule.id === 'rest') return { match: { type: 'FINAL', value: '' }, checks: [], missing: [] }
  if (rule.source) {
    return {
      match: null,
      checks: [{ type: 'RULE-SET', value: rule.id, hit: null }],
      missing: ['外部规则集内容'],
    }
  }
  const checks = [],
    missing = new Set()
  let match = null
  for (const c of clauses(rule)) {
    let hit = null,
      nested
    if (c.type === 'RULE-SET') {
      const sub = table.get(c.value)
      if (!sub || seen.has(sub.id) || sub.id === 'rest') missing.add('引用')
      else {
        nested = inspect(sub, req, table, new Set([...seen, rule.id]))
        hit = nested.match ? true : nested.missing.length ? null : false
        if (!hit) nested.missing.forEach((field) => missing.add(field))
      }
    } else {
      hit = single(c, req)
      if (hit === null) missing.add(matcherTypes[c.type])
    }
    checks.push({ ...c, hit })
    if (hit) {
      match = nested ? { ...nested.match, via: [table.get(c.value).name, ...(nested.match.via || [])] } : c
      break
    }
  }
  return { checks, match, missing: [...missing] }
}
export function matchRequest(rules, text, info = {}) {
  const req = parseRequest(text, info)
  const table = new Map(rules.map((r) => [r.id, r]))
  const trace = [],
    missing = new Set()
  let winner
  for (const [index, rule] of rules.entries()) {
    const item = { index, rule, ...inspect(rule, req, table) }
    trace.push(item)
    if (!winner && item.match) winner = item
    if (!winner) item.missing.forEach((f) => missing.add(f))
  }
  if (!winner) throw Error('方案缺少 FINAL')
  return {
    ...winner,
    req,
    trace,
    missing: [...missing],
    later: trace.filter((t) => t.index > winner.index && t.rule.id !== 'rest' && t.match),
  }
}
export function matchMany(rules, query, info = {}) {
  return query
    .split(/\r?\n/)
    .map((t) => t.trim())
    .filter(Boolean)
    .map((text) => {
      try {
        return { ...matchRequest(rules, text, info), text }
      } catch (error) {
        return { error: error.message, text }
      }
    })
}
export function decide(rules, host) {
  const { rule, match } = matchRequest(rules, host)
  return { rule, match: match.type === 'FINAL' ? undefined : match.value }
}
