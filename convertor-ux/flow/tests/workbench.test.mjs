import { test } from 'node:test'
import assert from 'node:assert/strict'
import {
  newPlan,
  row,
  builtinRef,
  groupRef,
  ruleTitle,
  policyInfo,
  policyName,
  decodePlan,
  encodePlan,
  publicPlan,
  reorder,
} from '../src/model.js'
import {
  address,
  domainOf,
  validServer,
  matchMany,
  matchRequest,
  matcherTypes,
  parseRequest,
  validateClause,
  usesRule,
} from '../src/matching.js'
import {
  nodeProtocols,
  fieldUnion,
  fieldGroups,
  clientsForNode,
  supportedBy,
  portableNode,
} from '../src/node-schema.js'

function listWith(...conditions) {
  const rule = {
    ...row('test', 'Example', builtinRef('block'), []),
    conditions: conditions.map(([type, value]) => ({ type, value: validateClause(type, value) })),
  }
  return [rule, ...newPlan(true).rules]
}

test('sample, blank and unmodified imported plans end in the sole FINAL → DIRECT', () => {
  for (const blank of [true, false]) {
    const p = newPlan(blank),
      last = p.rules.at(-1)
    assert.equal(p.rules.filter((r) => r.id === 'rest').length, 1)
    assert.equal(ruleTitle(p, last), 'FINAL')
    assert.equal(policyName(last, policyInfo(p, last.target, [])), 'DIRECT')
    assert.deepEqual(reorder(p.rules, 'rest', 0), p.rules)
    assert.equal(matchRequest(p.rules, 'absent.example').match.type, 'FINAL')
    p.rules.unshift(last)
    assert.equal(decodePlan(encodePlan(p)), null)
  }
})
test('existing non-default FINAL targets survive a round trip', () => {
  const p = newPlan()
  p.rules.at(-1).target = groupRef('daily')
  const decoded = decodePlan(encodePlan(p)).plan
  assert.equal(matchRequest(decoded.rules, 'example.test').rule.target.id, 'daily')
})
test('URL parsing keeps explicit/default ports, normalizes IDN and supports bracketed IPv6', () => {
  assert.equal(parseRequest('https://BÜCHER.example:8080/path').host, 'xn--bcher-kva.example')
  assert.equal(+parseRequest('http://a.example').port, 80)
  assert.equal(+parseRequest('https://a.example:443').port, 443)
  assert.equal(+parseRequest('[2001:db8::a]:443').port, 443)
  assert.equal(parseRequest('abc.test', { ip: '192.0.2.42' }).ip.toString(), '192.0.2.42')
  assert.throws(() => parseRequest('https://a:b@abc.test'))
  assert.throws(() => parseRequest('a.test:70000'))
  assert.throws(() => parseRequest('a.test', { ip: 'broken' }))
})
test('endpoint hosts accept IPv4, IPv6 and IDNs without silently converting IPs to domain rules', () => {
  for (const host of ['localhost', '例子.测试', '192.0.2.1', '2001:db8::1', '[::1]'])
    assert.equal(validServer(host), true, host)
  for (const host of ['host:443', 'a@b', 'test/path', 'https://a.test', 'a?x=1', '1.2.3.400', '[::1'])
    assert.equal(validServer(host), false, host)
  assert.equal(domainOf('https://192.0.2.1:443'), '')
  assert.equal(validateClause('DOMAIN', '*.test'), '')
  assert.equal(validateClause('DOMAIN-SUFFIX', '*.test'), 'test')
})

test('multi-request matching preserves order, rejects bad targets in isolation and skips inapplicable tests', () => {
  const results = matchMany(
    newPlan().rules,
    'www.youtube.com\nbad address\nhttps://github.com\n2001:db8::1\n\n',
  )
  assert.equal(results.length, 4)
  assert.equal(results[0].rule.id, 'youtube')
  assert.ok(results[1].error)
  assert.equal(results[2].rule.id, 'github')
  assert.equal(results[3].match.type, 'FINAL')
  assert.deepEqual(results[3].missing, [])
})
test('first match wins, trace also exposes later overlapping rules', () => {
  const rules = listWith(['DOMAIN', 'music.youtube.com'])
  rules.splice(1, 0, row('extra', 'Extra', builtinRef('local'), ['youtube.com']))
  const result = matchRequest(rules, 'music.youtube.com')
  assert.equal(result.rule.id, 'test')
  assert.equal(result.later[0].rule.id, 'extra')
  assert.equal(result.trace.at(-1).match.type, 'FINAL')
  assert.equal(matchRequest(rules, 'api.music.youtube.com').rule.id, 'extra')
})
test('port, process, user-agent, ASN, geo and typed domain rules use request context', () => {
  const tests = [
    ['DOMAIN', 'a.test', 'a.test'],
    ['DOMAIN-SUFFIX', 'a.test', 'app.a.test'],
    ['DOMAIN-KEYWORD', 'example', 'api.example.org'],
    ['DOMAIN-WILDCARD', '*.test', 'host.test'],
    ['DST-PORT', '8000-8100', 'a.test:8080'],
    ['SRC-PORT', '52000', 'a.test', { sport: '52000' }],
    ['NETWORK', 'udp', 'a.test', { network: 'UDP' }],
    ['PROCESS-NAME', 'Safari', 'a.test', { process: '/Applications/Safari' }],
    ['PROCESS-PATH', '/apps/*', 'a.test', { process: '/apps/Browser' }],
    ['USER-AGENT', 'Mozilla*', 'a.test', { agent: 'Mozilla/5.0' }],
    ['IP-ASN', 'AS64500', 'a.test', { asn: '64500' }],
    ['GEOIP', 'CN', 'a.test', { geo: 'cn' }],
    ['IP-CIDR', '192.0.2.0/24', 'a.test', { ip: '192.0.2.255' }],
    ['IP-CIDR6', '2001:db8::/32', '2001:db8::2'],
    ['SRC-IP-CIDR', '10.0.0.0/8', 'a.test', { src: '10.2.1.1' }],
  ]
  assert.equal(tests.length + 1, Object.keys(matcherTypes).length)
  for (const [type, value, input, context] of tests) {
    const rules = listWith([type, value])
    assert.equal(matchRequest(rules, input, context).match.type, type)
    assert.equal(matchRequest(rules, 'different.invalid').match.type, 'FINAL')
  }
  assert.deepEqual(matchRequest(listWith(['GEOIP', 'CN']), 'a.test').missing, ['目标国家或地区'])
})
test('inline RULE-SET resolves its child predicate and keeps the caller target', () => {
  const rules = listWith(['RULE-SET', 'child'])
  rules.splice(1, 0, row('child', '服务', builtinRef('local'), ['example.com']))
  assert.equal(usesRule(rules, 'test', 'child'), true)
  const hit = matchRequest(rules, 'api.example.com')
  assert.equal(hit.rule.target.id, 'block')
  assert.deepEqual(hit.match.via, ['服务'])
  rules[1].conditions = [{ type: 'RULE-SET', value: 'test' }]
  assert.equal(matchRequest(rules, 'missing.test').match.type, 'FINAL')
})
test('invalid CIDRs, ports and terminal clauses cannot be ordinary rules', () => {
  for (const [k, v] of [
    ['IP-CIDR', '10.0.0.3/44'],
    ['IP-CIDR6', '10.0.0.0/8'],
    ['IP-CIDR', '::1/128'],
    ['SRC-PORT', '-5'],
    ['DST-PORT', '65536'],
    ['DST-PORT', '8080-80'],
    ['FINAL', 'x'],
    ['MATCH', 'x'],
  ])
    assert.equal(validateClause(k, v), '')
  assert.ok(!address('999.9.9.9'))
})
test('every protocol has a disjoint three-client intersection and the remaining native fields are reachable', () => {
  assert.ok(nodeProtocols.length >= 30)
  for (const protocol of nodeProtocols) {
    const all = fieldUnion(protocol),
      grouped = fieldGroups(protocol),
      supported = supportedBy(protocol)
    assert.ok(all.length && supported.length, protocol)
    assert.equal(new Set(all.map((f) => f.key)).size, all.length)
    assert.equal(
      new Set(
        Object.values(grouped)
          .flat()
          .map((f) => f.key),
      ).size,
      all.length,
    )
    for (const f of all) {
      for (const alias of Object.values(f.aliases))
        assert.doesNotMatch(alias, /[!?#@]/, protocol + ' / ' + alias)
      assert.equal(f.sections.includes('common'), f.support.length === 3, f.key)
      if (f.support.length < 3) assert.deepEqual(f.sections, f.support)
      for (const client of f.support)
        assert.ok(supported.includes(client) && Object.hasOwn(clientsForNode, client))
    }
  }
})
test('node union preserves aliases, pairwise shared fields and protocol-only keys', () => {
  const fields = fieldUnion('Trojan')
  const keys = (protocol) => fieldUnion(protocol).map((f) => f.key)
  assert.deepEqual(fields.find((f) => f.key === 'sni').aliases, { surge: 'sni', mihomo: 'sni', sr: 'peer' })
  assert.deepEqual(fields.find((f) => f.key === 'interface-name').sections, ['surge', 'mihomo'])
  assert.deepEqual(fields.find((f) => f.key === 'test-url').sections, ['surge'])
  assert.deepEqual(fields.find((f) => f.key === 'routing-mark').sections, ['mihomo'])
  assert.ok(fields.some((f) => f.key === 'obfsParam' && f.sections.includes('sr')))
  assert.ok(keys('VLESS').includes('reality-public-key'))
  assert.ok(keys('VMess').includes('tlsmirror-opts.primary-key'))
  assert.ok(keys('WireGuard').includes('private-key'))
  assert.ok(!keys('Trojan').includes('psk'))
  assert.deepEqual(supportedBy('Juicity'), ['sr'])
  assert.deepEqual(supportedBy('OpenVPN'), ['mihomo'])
  assert.deepEqual(supportedBy('External'), ['surge'])
})
test('trial links omit sensitive material and native extra fields, nonsecret selections round-trip', () => {
  const plan = newPlan()
  const node = {
    name: 'Test',
    protocol: 'Trojan',
    host: 'edge.example.test',
    port: 443,
    region: '香港',
    params: {
      password: 'demo-secret',
      sni: 'api.example.test',
      'routing-mark': 128,
      'ws-headers': 'private-header',
      'tls-private-key': 'private-value',
    },
    extensions: { sr: { abc: 'native-value' } },
  }
  plan.sources.push({ id: 'self', name: '我的节点', custom: true, links: {}, nodes: [node] })
  plan.sources[0].addresses = { Surge: 'https://example.test/?token=example-secret' }
  const str = JSON.stringify(publicPlan(plan))
  for (const s of ['demo-secret', 'private-header', 'private-value', 'native-value', 'example-secret'])
    assert.ok(!str.includes(s))
  assert.equal(node.params.password, 'demo-secret')
  assert.deepEqual(decodePlan(encodePlan(plan)).plan.sources.at(-1).nodes[0].params, {
    sni: 'api.example.test',
    'routing-mark': 128,
  })
  assert.deepEqual(
    portableNode({
      protocol: 'OpenVPN',
      params: { 'tls-crypt': 'opaque', 'tls-crypt-v2': 'opaque', username: 'user', proto: 'tcp' },
    }).params,
    { proto: 'tcp' },
  )
  assert.equal(portableNode({ protocol: 'VLESS', params: { uuid: 'dummy' } }).params.uuid, undefined)
})
