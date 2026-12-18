import { nativeFields, nativeTypes } from './mihomo-fields.js'

// Protocol dictionaries contain native field names, not a lowest-common-denominator model.
// ? = optional boolean, # = number, @ = structured, ! = sensitive. Data only.
const surgeTLS =
  '?skip-cert-verify sni server-cert-verify-name server-cert-fingerprint-sha256 alpn client-fingerprint ech-config client-cert'
const sCommon =
  'interface ?allow-other-interface ?dns-follow-interface ?no-error-alert ip-version ?hybrid ?tfo #tos ?ecn block-quic test-url #test-timeout test-udp underlying-proxy'
const sShadow = '!shadow-tls-password shadow-tls-sni #shadow-tls-version'
const sWS = '?ws ws-path @ws-headers ?ws-http-upgrade'
const sHop = 'port-hopping #port-hopping-interval'
const sHTTP = 'username !password ?always-use-connect @headers'
const sSocks = 'username !password ?udp-relay'
const sVpn =
  'section-name underlying-proxy test-url #test-timeout mtu dns-server ?prefer-ipv6 ?allow-peer-access peer-passthrough-ports #listen-port'
const sX =
  '?xhttp xhttp-path xhttp-host xhttp-mode @xhttp-headers xhttp-padding-bytes ?xhttp-padding-obfs xhttp-padding-key xhttp-padding-header xhttp-padding-placement xhttp-padding-method xhttp-uplink-method xhttp-session-placement xhttp-session-key xhttp-session-table #xhttp-session-length xhttp-seq-placement xhttp-seq-key xhttp-uplink-data-placement xhttp-uplink-data-key xhttp-uplink-chunk-size ?xhttp-no-grpc-header xhttp-max-each-post-bytes xhttp-min-posts-interval xhttp-xmux-max-concurrency xhttp-xmux-max-connections xhttp-xmux-max-reuse-times xhttp-xmux-max-request-times xhttp-xmux-max-reusable-secs xhttp-xmux-keep-alive'
const sTuic = [surgeTLS, sHop, '!token uuid !password']
const surge = {
  HTTP: [sHTTP],
  HTTPS: [sHTTP, surgeTLS],
  'HTTP/2': [sHTTP, surgeTLS, '#max-streams ?udp-relay'],
  SOCKS5: [sSocks],
  'SOCKS5-TLS': [sSocks, surgeTLS],
  Shadowsocks: ['encrypt-method !password ?udp-relay #udp-port obfs obfs-host obfs-uri'],
  Snell: ['!psk #version ?reuse obfs obfs-host obfs-uri #udp-port mode'],
  Trojan: ['!password', surgeTLS, sWS],
  VMess: ['username encrypt-method ?vmess-aead ?tls', surgeTLS, sWS],
  VLESS: [
    'username flow reality-public-key reality-short-id reality-mldsa65-verify encryption ?tls ?grpc grpc-service-name grpc-mode grpc-authority',
    surgeTLS,
    sWS,
    sX,
  ],
  TUIC: sTuic,
  'TUIC v5': sTuic,
  Hysteria2: ['!password #download-bandwidth !salamander-password !gecko-password', surgeTLS, sHop],
  AnyTLS: ['!password ?reuse', surgeTLS],
  TrustTunnel: [
    'username !password @headers #max-streams ?h3 !client-random-auth-key client-random-prefix',
    surgeTLS,
  ],
  MASQUE: ['username !password', surgeTLS, sHop],
  SSH: ['username !password !private-key #idle-timeout server-fingerprint'],
  WireGuard: [
    sVpn,
    '!private-key private-key-keystore-name self-ip self-ip-v6 public-key allowed-ips !preshared-key #keepalive client-id @peer',
  ],
  Tailscale: [
    sVpn,
    'interface !auth-key ?interactive-login control-url hostname ?auto-add-magic-dns-rule magic-dns-short-name exit-node ?derp-only idle-keepalive',
  ],
  External: ['exec #local-port @args @addresses ?udp-relay'],
}
const miExtra = {
  ECHOptions: '?enable config query-server-name',
  ShadowTLSOptions: '#version !password',
  RestlsOptions: '!password version-hint restls-script',
  JLSOptions: 'username !password',
  RealityOptions: 'public-key short-id ?support-x25519mlkem768 mldsa65-verify',
  Mirror:
    '!primary-key @explicit-nonce-ciphersuites ?defer-instance-derived-write-time transport-layer-padding connection-enrolment.primary-ingress-outbound connection-enrolment.primary-egress-outbound ?sequence-watermarking-enabled @embedded-traffic-generator.steps',
  SMux: '?enabled protocol #max-connections #min-streams #max-streams ?statistic ?only-tcp ?padding ?brutal-opts.enabled #brutal-opts.up #brutal-opts.down',
  Plugin:
    'mode host path ?tls ?mux @headers ?skip-cert-verify ?v2ray-http-upgrade ?v2ray-http-upgrade-fast-open #version !password version-hint restls-script',
  Obfs: 'mode host !password #version alpn username version-hint restls-script',
}
const miNested = {
  'ech-opts': 'ECHOptions',
  'shadow-tls-opts': 'ShadowTLSOptions',
  'restls-opts': 'RestlsOptions',
  'jls-opts': 'JLSOptions',
  'reality-opts': 'RealityOptions',
  'plugin-opts': 'Plugin',
  'tlsmirror-opts': 'Mirror',
  'obfs-opts': 'Obfs',
}
const miNames = { ...nativeTypes, HTTPS: 'Http', 'SOCKS5-TLS': 'Socks5', 'TUIC v5': 'Tuic' }
function miKeys(key, prefix = '') {
  const decl = nativeFields[key] || miExtra[key]
  if (!decl) throw Error('Unknown field set ' + key)
  return decl.split(' ').flatMap((token) => {
    const [field, nested] = token.split(':')
    const name = field.replace(/^[?#@!]/, '')
    const child = nested || miNested[name]
    if (child) return miKeys(child, prefix + name + '.')
    if (!prefix && ['name', 'server', 'port'].includes(name)) return []
    return [(field === name ? '' : field[0]) + prefix + name]
  })
}
const srTLS = 'peer ?allowInsecure alpn ?tls13 ?skip-common-name-verify cert sha256 tls-fingerprint ech'
const srTransport =
  'obfs @obfsParam obfs-host obfs-uri @obfs-headers ?mux ?xudp ?packetEncoding grpc-service-name'
const srShadow = '!shadow-tls-password shadow-tls-sni #shadow-tls-version'
const srCommon = '?udp ?tfo proxychain'
const srAuth = 'user !password'
const srHttp = [srAuth, srTLS, '@headers']
const srTuic = [
  srTLS,
  srAuth,
  '!token #version congestion-controller udp-relay-mode ?reduce-rtt ?disable-sni alpn #heartbeat-interval',
]
const srHy = [srTLS, '!auth obfs obfsParam #upmbps #downmbps ports #hop-interval ?fast-open']
const sr = {
  HTTP: [srAuth, '@headers'],
  HTTPS: srHttp,
  'HTTP/2': srHttp,
  'HTTP/3': srHttp,
  SOCKS5: [srAuth],
  'SOCKS5-TLS': [srAuth, srTLS],
  Shadowsocks: [
    'method !password plugin @plugin-opts obfs obfs-host obfs-uri @obfsParam ?udp-over-tcp ?tls',
    srShadow,
  ],
  ShadowsocksR: ['method !password protocol protocol-param obfs obfs-param'],
  Snell: ['!password #version obfs obfs-host obfs-uri', srShadow],
  Trojan: ['!password', srTLS, srTransport],
  VMess: ['!password method #alterId ?tls', srTLS, srTransport],
  VLESS: [
    '!password flow encryption ?tls reality-public-key reality-short-id reality-spider-x @xhttp',
    srTLS,
    srTransport,
  ],
  Hysteria: [...srHy, 'protocol auth-str recv-window-conn recv-window ?disable-mtu-discovery'],
  Hysteria2: [...srHy, '!obfs-password'],
  TUIC: srTuic,
  'TUIC v5': srTuic,
  Juicity: [srAuth, srTLS, 'congestion-control pinned-certchain-sha256'],
  WireGuard: ['!privateKey publicKey !presharedKey ip ipv6 dns #mtu #keepalive reserved allowedIPs'],
  SSH: ['user !password !privateKey !passphrase host-key'],
  AnyTLS: [
    '!password #idle-session-check-interval #idle-session-timeout #min-idle-session ?disable-reuse',
    srTLS,
  ],
  Mieru: [srAuth, 'transport port-range multiplexing handshake-mode traffic-pattern'],
  Relay: [srAuth, '?tls ?mux'],
  OpenConnect: [srAuth, 'group !cookie servercert'],
  TrustTunnel: [srAuth, srTLS, '?quic'],
  MASQUE: [srAuth, srTLS, '!privateKey publicKey ip ipv6 #mtu'],
  Sudoku: ['!key aead-method #padding-min #padding-max table-type custom-table ?multiplex @httpmask'],
  Brook: ['!password obfs @obfsParam ?tls', srTLS],
  Lua: ['@script @params'],
  Tailscale: ['!auth-key hostname control-url exit-node ?accept-routes'],
}
const entries = { surge, mihomo: miNames, sr }
export const clientsForNode = { surge: 'Surge', mihomo: 'Mihomo', sr: 'Shadowrocket' }
export const nodeTabs = { common: '交集', surge: 'Surge', mihomo: 'Mihomo', sr: 'SR 专属' }
export const supportedBy = (protocol) =>
  Object.keys(entries).filter((k) => Object.hasOwn(entries[k], protocol))
export const nodeProtocols = [
  ...new Set([
    'Trojan',
    'Shadowsocks',
    'VLESS',
    'Snell',
    'VMess',
    'WireGuard',
    'SSH',
    ...Object.keys(surge),
    ...Object.keys(miNames),
    ...Object.keys(sr),
  ]),
]
export const noEndpoint = (protocol) =>
  ['External', 'Tailscale', 'EasyTier', 'ZeroTier', 'Lua'].includes(protocol)

function native(protocol, client) {
  if (client === 'mihomo') {
    const keys = miKeys(miNames[protocol] + 'Option')
    if (protocol === 'WireGuard') keys.push(...miKeys('WireGuardPeerOption'))
    return [...miKeys('BasicOption'), ...keys, ...miKeys('SMux', 'smux.')]
  }
  if (client === 'surge') {
    const common = ['WireGuard', 'Tailscale'].includes(protocol) ? '' : sCommon
    const shadow = [
      'HTTP',
      'SOCKS5',
      'Shadowsocks',
      'Snell',
      'VMess',
      'VLESS',
      'Trojan',
      'AnyTLS',
      'SSH',
    ].includes(protocol)
      ? sShadow
      : ''
    return [common, shadow, ...surge[protocol]].join(' ').split(' ').filter(Boolean)
  }
  return [srCommon, ...sr[protocol]].join(' ').split(' ')
}

const commonAlias = {
  'encrypt-method': 'cipher',
  'udp-relay': 'udp',
  interface: 'interface-name',
  'underlying-proxy': 'dialer-proxy',
  'server-cert-verify-name': 'name-cert-verify',
  'server-cert-fingerprint-sha256': 'fingerprint',
  'ws-opts.path': 'ws-path',
  'ws-opts.headers': 'ws-headers',
  'ws-opts.v2ray-http-upgrade': 'ws-http-upgrade',
  'grpc-opts.grpc-service-name': 'grpc-service-name',
  'port-hopping': 'ports',
  'port-hopping-interval': 'hop-interval',
  'reality-opts.public-key': 'reality-public-key',
  'reality-opts.short-id': 'reality-short-id',
  'reality-opts.mldsa65-verify': 'reality-mldsa65-verify',
  'shadow-tls-opts.password': 'shadow-tls-password',
  'shadow-tls-opts.version': 'shadow-tls-version',
  'ech-opts.config': 'ech-config',
  'obfs-opts.mode': 'obfs',
  'obfs-opts.host': 'obfs-host',
  servername: 'sni',
  peer: 'sni',
  allowInsecure: 'skip-cert-verify',
  'tls-fingerprint': 'client-fingerprint',
  'self-ip': 'ip',
  'self-ip-v6': 'ipv6',
  'dns-server': 'dns',
  'persistent-keepalive': 'keepalive',
  'client-id': 'reserved',
  privateKey: 'private-key',
  publicKey: 'public-key',
  presharedKey: 'pre-shared-key',
  'preshared-key': 'pre-shared-key',
  allowedIPs: 'allowed-ips',
}
function fieldKey(protocol, client, name) {
  if (client === 'mihomo' && name === 'ws-headers') return 'legacy-ws-headers'
  const identifier = ['VLESS', 'VMess'].includes(protocol)
  if (client === 'surge' && name === 'username' && identifier) return 'uuid'
  if (client === 'sr') {
    if (name === 'password' && identifier) return 'uuid'
    if (name === 'password' && protocol === 'Snell') return 'psk'
    if (name === 'user') return ['TUIC', 'TUIC v5', 'Juicity'].includes(protocol) ? 'uuid' : 'username'
    if (name === 'auth' && protocol === 'Hysteria2') return 'password'
    if (name === 'method') return 'cipher'
    if (name === 'obfs-uri' && ['VMess', 'VLESS', 'Trojan'].includes(protocol)) return 'ws-path'
    if (name === 'obfs-headers') return 'ws-headers'
    if (name === 'passphrase') return 'private-key-passphrase'
    if (name === 'packetEncoding') return 'packet-encoding'
    if (name === 'proxychain') return 'dialer-proxy'
  }
  if (name === 'peer' && protocol === 'WireGuard') return 'peer'
  if (
    name === 'private-key' &&
    [
      'Trojan',
      'VMess',
      'VLESS',
      'AnyTLS',
      'Hysteria',
      'Hysteria2',
      'TUIC',
      'TUIC v5',
      'HTTP',
      'HTTPS',
      'SOCKS5',
      'SOCKS5-TLS',
      'GOST Relay',
      'TrustTunnel',
    ].includes(protocol)
  )
    return 'tls-private-key'
  return commonAlias[name] || name
}
const captions = {
  ip: '本地 IPv4',
  ipv6: '本地 IPv6',
  mtu: '最大传输单元',
  reserved: '保留字节',
  'allow-other-interface': '允许其他接口',
  'dns-follow-interface': 'DNS 跟随接口',
  'no-error-alert': '关闭错误提醒',
  hybrid: '混合网络',
  tos: '服务类型',
  ecn: '显式拥塞通知',
  tls13: 'TLS 1.3',
  'skip-common-name-verify': '跳过通用名校验',
  obfsParam: '混淆参数',
  'obfs-headers': '混淆请求头',
  'shadow-tls-password': 'Shadow TLS 密码',
  'shadow-tls-sni': 'Shadow TLS 主机名',
  'shadow-tls-version': 'Shadow TLS 版本',
  'ss-opts.enabled': '启用二次加密',
  'ss-opts.method': '二次加密算法',
  'ss-opts.password': '二次加密密码',
  'vmess-aead': 'VMess AEAD',
  'ws-http-upgrade': 'HTTP Upgrade',
  'grpc-service-name': 'gRPC 服务名',
  'disable-sni': '禁用 SNI',
  'routing-mark': '路由标记',
  'udp-relay-mode': 'UDP 模式',
  'congestion-controller': '拥塞控制',
  'download-bandwidth': '下载带宽',
  'obfs-password': '混淆密码',
  'client-cert': '客户端证书',
  'reality-mldsa65-verify': 'ML-DSA-65 验证',
  'reality-spider-x': 'SpiderX',
  'obfs-param': '混淆参数',
  'auth-str': '认证字符串',
  username: '用户名',
  password: '密码',
  uuid: 'UUID',
  cipher: '加密方式',
  psk: '预共享密钥',
  token: '令牌',
  sni: '服务器名称',
  tls: 'TLS',
  'skip-cert-verify': '跳过证书校验',
  'name-cert-verify': '证书校验名称',
  fingerprint: '证书指纹',
  'client-fingerprint': '客户端指纹',
  udp: 'UDP 转发',
  tfo: 'TCP 快速打开',
  mptcp: '多路径 TCP',
  'interface-name': '出站接口',
  'ip-version': 'IP 版本',
  'dialer-proxy': '上游代理',
  'test-url': '测试地址',
  'test-timeout': '测试超时',
  'test-udp': 'UDP 测试',
  'block-quic': '阻止 QUIC',
  alpn: '应用层协议',
  network: '传输层',
  flow: '流控',
  alterId: '额外 ID',
  'ws-path': 'WebSocket 路径',
  'ws-headers': 'WebSocket 请求头',
  ws: 'WebSocket',
  obfs: '混淆方式',
  'obfs-host': '混淆主机',
  'obfs-uri': '混淆路径',
  plugin: '插件',
  'public-key': '公钥',
  'private-key': '私钥',
  'pre-shared-key': '预共享密钥',
  'allowed-ips': '允许的地址',
  dns: 'DNS',
  keepalive: '保活间隔',
  'tls-private-key': '客户端私钥',
  certificate: '客户端证书',
  version: '版本',
  ports: '端口范围',
  'hop-interval': '跳跃间隔',
  up: '上行带宽',
  down: '下行带宽',
  'reality-public-key': 'Reality 公钥',
  'reality-short-id': 'Reality 短 ID',
  auth: '认证',
}
const important = [
  'username',
  'uuid',
  'password',
  'psk',
  'cipher',
  'token',
  'auth',
  'auth-str',
  'private-key',
  'public-key',
  'ip',
  'ipv6',
  'network-name',
  'network-secret',
  'exec',
  'local-port',
  'sni',
  'tls',
  'udp',
  'tfo',
  'alpn',
  'skip-cert-verify',
  'network',
  'flow',
  'version',
  'obfs',
  'plugin',
]
function category(field) {
  const id = field.key
  if (important.includes(id)) return '连接与认证'
  if (/^(smux|mux|multiplex)/.test(id)) return '多路复用'
  if (/tls|alpn|fingerprint|cert|ech|reality|sni|jls/.test(id)) return 'TLS 与证书'
  if (/^(ws|grpc|h2|xhttp|mekya|mkcp|http|plugin|obfs|shadow|packet|ss-opts)/.test(id)) return '传输与混淆'
  if (/interface|ip-version|test-|hybrid|mptcp|mark|proxy|dns|alerts|quic|tos|ecn/.test(id))
    return '连接选项'
  return '协议参数'
}
export function confidential(name) {
  return (
    /password|passwd|passphrase|private[-_]?key|(?:^|[-_.])key$|token|secret|userkey|cookie|tls-crypt|uuid|psk|(^|[.-])auth($|[.-])|headers|script|cert$|peer[s]?$|^params$|^args$|obfs-?param|traffic-pattern|\.steps$|^xhttp$/i.test(
      name,
    ) && !/public-key|host-key/.test(name)
  )
}
export function fieldUnion(protocol) {
  const merged = new Map()
  for (const client of supportedBy(protocol)) {
    for (const spec of native(protocol, client)) {
      const [rawKey] = spec.split(':')
      const keyName = rawKey.replace(/^[#?@!]/, '')
      const key = fieldKey(protocol, client, keyName)
      const kind = { '#': 'number', '?': 'boolean', '@': 'structured', '!': 'secret' }[rawKey[0]] || 'text'
      if (!merged.has(key)) {
        const label = key === 'ip' && protocol === 'TUIC' ? '服务器 IP' : captions[key] || keyName
        merged.set(key, {
          key,
          label,
          kind: confidential(key) && kind !== 'boolean' ? 'secret' : kind,
          aliases: {},
        })
      }
      const f = merged.get(key)
      if (f.aliases[client] && f.aliases[client] !== keyName) throw Error(protocol + ': duplicate ' + key)
      f.aliases[client] = keyName
    }
  }
  const sorted = [...merged.values()].map((f) => {
    const support = Object.keys(f.aliases)
    return {
      ...f,
      support,
      category: support.length === 2 ? '两端共用' : category(f),
      sections: support.length === 3 ? ['common'] : support,
    }
  })
  return sorted.sort(
    (a, b) =>
      (important.indexOf(a.key) < 0 ? 100 : important.indexOf(a.key)) -
      (important.indexOf(b.key) < 0 ? 100 : important.indexOf(b.key)),
  )
}

export function fieldGroups(protocol) {
  const all = fieldUnion(protocol)
  return Object.fromEntries(
    Object.keys(nodeTabs).map((tab) => [tab, all.filter((f) => f.sections.includes(tab))]),
  )
}
export function portableNode(node) {
  if (!node.params && !node.extensions) return node
  const { extensions, params, ...rest } = node
  const secrets = new Set(
    fieldUnion(node.protocol)
      .filter((f) => f.kind === 'secret')
      .map((f) => f.key),
  )
  const clean = Object.fromEntries(
    Object.entries(params || {}).filter(
      ([k]) => k !== 'username' && !k.endsWith('.username') && !secrets.has(k) && !confidential(k),
    ),
  )
  return { ...rest, params: clean }
}
