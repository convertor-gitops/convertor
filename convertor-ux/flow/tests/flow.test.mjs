import { test } from 'node:test'
import assert from 'node:assert/strict'
import {
  newPlan,
  builtins,
  builtinRef,
  groupRef,
  proxyRef,
  policyInfo,
  proxyUsers,
  samePolicy,
  exampleSource,
  all,
  atom,
  evaluate,
  summary,
  validExpr,
  sample,
  encodePlan,
  decodePlan,
  clients,
  domainOf,
  decide,
  reorder,
  reaches,
  row,
  groupUsers,
} from '../src/model.js'

test('domains compare on label boundaries and use first match', () => {
  const p = newPlan()
  const address = domainOf('HTTPS://Music.YouTube.com:443/music?list=1')
  assert.equal(address, 'music.youtube.com')
  assert.equal(decide(p.rules, address).rule.id, 'youtube')
  assert.equal(decide(p.rules, 'notyoutube.com').rule.id, 'rest')
  assert.equal(domainOf('https://example.test@demo.test'), '')
  assert.equal(domainOf('foo bar.net'), '')
  const music = row('music', 'Music', builtinRef('local'), [address])
  const list = [music, ...p.rules]
  assert.equal(decide(list, address).rule.id, 'music')
  assert.equal(decide(reorder(list, 'music', 4), address).rule.id, 'youtube')
})
test('a website-specific route keeps the original fallback and earlier rules intact', () => {
  const p = newPlan(),
    host = 'radio.example.test'
  const rules = [...p.rules.slice(0, -1), row('r', 'Radio', groupRef('media'), [host]), p.rules.at(-1)]
  assert.deepEqual(decide(rules, host).rule.target, groupRef('media'))
  assert.deepEqual(decide(rules, 'live.' + host).rule.target, groupRef('media'))
  assert.deepEqual(decide(rules, 'example.test').rule.target, builtinRef('local'))
  assert.deepEqual(reorder(rules, 'rest', 0), rules)
  assert.equal(reorder(rules, 'r', 200).at(-1).id, 'rest')
})
test('a shared destination has three independent inbound rules', () => {
  const p = newPlan(),
    group = p.groups.find((g) => g.id === 'media')
  assert.deepEqual(groupUsers(p, group), ['YouTube', 'Netflix', 'Spotify'])
  p.rules.find((r) => r.name === 'YouTube').target = groupRef('daily')
  assert.deepEqual(groupUsers(p, group), ['Netflix', 'Spotify'])
  assert.deepEqual(decide(p.rules, 'youtu.be').rule.target, groupRef('daily'))
})
test('63 samples, 6 tagged candidates, 2 excluded, 4 final', () => {
  const p = newPlan(),
    n = sample(p),
    where = p.groups.find((g) => g.id === 'media').where
  assert.equal(n.length, 63)
  const result = evaluate(n, where)
  assert.equal(result.included.length, 4)
  assert.equal(result.excluded.length, 2)
  assert.equal(summary(result.excluded[1].reason, p), '名称包含「备用」')
  assert.ok(result.excluded.every((r) => r.source === 'backup'))
  assert.equal(evaluate(n, all(where.terms.slice(0, 1))).included.length, 6)
})
test('changing upstream items never rewrites saved conditions', () => {
  const p = newPlan(),
    where = p.groups.find((g) => g.id === 'media').where
  const before = structuredClone(where)
  const s = p.sources[0]
  s.nodes[0].name = '改名'
  assert.equal(evaluate(sample(p), where).included.length, 3)
  s.nodes.push({ ...s.nodes[0], name: '首尔 04 · 影音' })
  assert.equal(evaluate(sample(p), where).included.length, 4)
  assert.deepEqual(where, before)
})
test('nested groups, per-source scope, literal validation and expressions', () => {
  const p = newPlan(),
    n = sample(p)
  const choice = { logic: 'any', terms: [atom('region', '日本'), atom('region', '新加坡')] }
  const condition = all([atom('source', 'main'), choice])
  assert.equal(evaluate(n, condition).included.length, 15)
  assert.equal(evaluate(n, all([{ ...choice, not: true }])).included.length, 41)
  assert.equal(validExpr(all([atom('name', '')])), false)
  assert.equal(validExpr(all([atom('port', '65536')])), false)
  assert.equal(validExpr(all([atom('port', '443')])), true)
  assert.equal(evaluate(n, all([atom('name', '备用，影音')])).included.length, 25)
})
test('prevent cycles in strategy references', () => {
  const p = newPlan()
  p.groups.find((g) => g.id === 'media').refs = ['daily']
  p.groups.find((g) => g.id === 'daily').refs = ['base']
  assert.ok(reaches(p.groups, 'media', 'base'))
  assert.ok(!reaches(p.groups, 'base', 'media'))
})
test('client choice and editable plan round trip with no live upstream dependency', () => {
  for (const client of clients)
    for (const blank of [true, false]) {
      const p = newPlan(blank)
      const encoded = encodePlan(p, client)
      assert.match(encoded, /^[\w-]+$/)
      assert.deepEqual(decodePlan(encoded), { client, plan: p })
    }
  assert.equal(decodePlan('bad link'), null)
})

test('a rule set targets one group, a builtin, or a single proxy without creating a group', () => {
  const p = newPlan(),
    nodes = sample(p),
    original = structuredClone(p.groups)
  const r = p.rules.find((r) => r.id === 'youtube')
  assert.deepEqual(r.target, groupRef('media'))
  assert.ok(p.groups.every((g) => !builtins.some((b) => b.id === g.id)))
  for (const b of builtins) {
    r.target = builtinRef(b.id)
    assert.equal(policyInfo(p, decide(p.rules, 'youtube.com').rule.target, nodes).code, b.code)
  }
  r.target = proxyRef(nodes[2])
  assert.equal(policyInfo(p, decide(p.rules, 'youtu.be').rule.target, nodes).name, '香港 03')
  assert.deepEqual(p.groups, original)
  assert.deepEqual(groupUsers(p, p.groups[0]), ['Netflix', 'Spotify'])
  assert.ok(!samePolicy(groupRef('local'), builtinRef('local')))
})
test('a direct node stays bound to its name and source, never the list position', () => {
  const p = newPlan()
  const t = decide(p.rules, 'telegram.org').rule.target
  p.sources.push(exampleSource('other', '同名测试'))
  p.sources[0].nodes.reverse()
  assert.equal(policyInfo(p, t, sample(p)).from, '星海')
  assert.deepEqual(
    proxyUsers(p, 'main', '香港 03').map((r) => r.name),
    ['Telegram'],
  )
  assert.equal(proxyUsers(p, 'other').length, 0)
  const prior = sample(p).find((n) => n.source === 'other' && n.name === '香港 03')
  assert.ok(!samePolicy(t, proxyRef(prior)))
  p.sources[0].nodes = p.sources[0].nodes.filter((n) => n.name !== '香港 03')
  assert.equal(policyInfo(p, t, sample(p)).issue, '未匹配')
})
test('single proxy can be selected for the fallback, exported and restored', () => {
  const p = newPlan()
  p.rules.at(-1).target = proxyRef(sample(p).at(-1))
  const { plan } = decodePlan(encodePlan(p))
  const t = decide(plan.rules, 'news.example.test').rule.target
  assert.equal(t.kind, 'proxy')
  assert.deepEqual(t, p.rules.at(-1).target)
  assert.equal(policyInfo(plan, t, sample(plan)).from, '北辰')
})
test('existing prototype links keep their group and builtin targets after the UI change', () => {
  const p = newPlan(true)
  p.groups.push({ id: 'local', builtin: true })
  p.rules.unshift(row('a', '网站', 'local', ['example.test']))
  p.rules.at(-1).target = 'base'
  const raw = JSON.stringify({ version: 1, client: 'Mihomo', plan: p })
  const parsed = decodePlan(Buffer.from(raw).toString('base64url')).plan
  assert.deepEqual(
    parsed.rules.map((r) => r.target),
    [builtinRef('local'), groupRef('base')],
  )
  assert.deepEqual(
    parsed.groups.map((g) => g.id),
    ['base'],
  )
})
