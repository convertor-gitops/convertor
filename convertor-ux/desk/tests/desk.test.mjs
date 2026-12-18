import test from 'node:test'
import assert from 'node:assert/strict'
import { atom, branch, complete, evaluate, matches } from '../src/selection.js'
import { fromLink, importNodes, localLink, sampleSource } from '../src/transfer.js'
import {
  byId,
  canAdd,
  clients,
  connect,
  findItems,
  initialDoc,
  looseObjects,
  materials,
  member,
  pairing,
  placeRow,
  preview,
  remove,
  rowsOf,
} from '../src/desk.js'

test('the desk shows drafts separately, and combines only consecutive routes', () => {
  const d = initialDoc()
  assert.deepEqual(
    rowsOf(d).map((w) => w.rules.map((r) => r.name)),
    [['广告'], ['国际流媒体', '音乐'], ['国内网站', '微软服务'], ['其余所有流量']],
  )
  assert.deepEqual(
    looseObjects(d, materials(d, preview(d).all)).map((i) => i.name),
    ['AI', 'AI 专用'],
  )
  connect(d, 'r3', 'reject')
  assert.deepEqual(
    rowsOf(d).map((w) => w.to),
    ['reject', 'g1', 'reject', 'direct', 'final'],
  )
  connect(d, 'r6', 'g2')
  assert.deepEqual(
    d.rules.map((r) => r.id),
    ['r1', 'r2', 'r3', 'r4', 'r5', 'r6', 'rest'],
  )
})
test('the default sample has 63 nodes and 6 candidates, with precisely 2 excluded', () => {
  const d = initialDoc(),
    p = preview(d)
  assert.equal(p.all.length, 63)
  assert.deepEqual(
    ['香港', '日本', '新加坡', '美国', '土耳其'].map((n) => p.pool('R:' + n).length),
    [21, 13, 10, 16, 3],
  )
  const m = d.groups[0].members[0]
  assert.deepEqual(
    p.inspect(m).chosen.map((n) => n.name),
    ['香港 01', '香港 02', '美国 07', '美国 08'],
  )
  assert.deepEqual(
    p.inspect(m).excluded.map((e) => e.node.name),
    ['香港 - 备用', '美国 - 备用'],
  )
  m.where.children.pop()
  assert.equal(preview(d).pool('g1').length, 6)
})
test('nested selection, negation, per-source identity and port validation', () => {
  const d = initialDoc(),
    p = preview(d)
  const either = branch([atom('region', '香港'), atom('region', '美国')], 'any')
  const tree = branch([either, atom('source', 'backup', true), atom('name', '01,02')])
  assert.equal(evaluate(p.all, tree).chosen.length, 4)
  assert.equal(evaluate(p.all, tree).excluded.length, 0)
  assert.equal(evaluate(p.all, branch([atom('port', '8443')])).chosen.length, 16)
  assert.ok(matches(p.all[0], atom('name', '日本 01, 香港 01', false, 'one')))
  assert.ok(!matches(p.all[0], { ...either, not: true }))
  assert.equal(complete(atom('name', '，')), false)
  assert.equal(complete(atom('port', '65536')), false)
  assert.equal(complete(atom('port', '443')), true)
})
test('a subscription update changes member results without changing stored selectors', () => {
  const d = initialDoc(),
    saved = structuredClone(d.groups)
  d.sources[0].nodes.push({ ...d.sources[0].nodes[0], name: '香港 新线' })
  assert.equal(preview(d).pool('g1').length, 5)
  d.sources.length = 0
  assert.equal(preview(d).pool('g1').length, 0)
  assert.deepEqual(d.groups, saved)
})
test('a plain click cannot redirect connected rules and nested references never form loops', () => {
  const d = initialDoc()
  assert.equal(pairing(d, 'r3', 'g2'), undefined)
  assert.equal(pairing(d, 'g2', 'r3'), undefined)
  assert.equal(pairing(d, 'r3', 'g2', true).target, 'g2')
  assert.equal(pairing(d, 'r6', 'g2').target, 'g2')
  assert.equal(pairing(d, 'g2', 'r6', true).rule, 'r6')
  assert.equal(canAdd(d, 'g2', 'g2'), false)
  d.groups[0].members.push(member('g2'))
  assert.equal(canAdd(d, 'g2', 'g1'), false)
  assert.equal(canAdd(d, 'g1', 'g2'), false)
  assert.equal(preview(d).pool('g1').length, 18)
})
test('reordering keeps the fallback last and preserves the order inside a row', () => {
  const d = initialDoc()
  placeRow(d, 'r2', -1)
  placeRow(d, 'rest', -3)
  assert.deepEqual(
    rowsOf(d).map((w) => w.id),
    ['r2', 'r1', 'r4', 'rest'],
  )
  assert.deepEqual(
    rowsOf(d)[0].rules.map((r) => r.id),
    ['r2', 'r3'],
  )
  remove(d, 'final')
  assert.ok(byId(d.groups, 'final'))
  remove(d, 'g1')
  assert.equal(byId(d.rules, 'r2').to, null)
  assert.equal(byId(d.rules, 'r3').to, null)
})
test('quick find matches aliases and rule contents without interpreting commands', () => {
  const d = initialDoc(),
    shelf = materials(d, preview(d).all)
  assert.equal(findItems(d, shelf, 'HK')[0].id, 'R:香港')
  assert.equal(findItems(d, shelf, 'netflix')[0].id, 'r2')
  assert.deepEqual(
    findItems(d, shelf, '播客').map((v) => v.create),
    ['group', 'rule'],
  )
  assert.ok(!findItems(d, shelf, 'AI').some((v) => v.create === 'group'))
})
test('local paste and file previews only use display information', () => {
  assert.equal(importNodes('[Proxy]\n日本 03 = ss, host, 443\n[Rule]\nx').at(0).region, '日本')
  assert.equal(
    importNodes('proxies:\n  - name: 香港 01\n    type: trojan\n    port: 443\n').at(0).protocol,
    'TROJAN',
  )
  assert.deepEqual(
    importNodes('ss://demo#HK%2001').map((n) => n.name),
    ['HK 01'],
  )
  const source = sampleSource('https://sample.example.test/sub?token=fake', initialDoc(true))
  assert.equal(source.name, 'sample.example.test')
  assert.ok(!JSON.stringify(source).includes('token'))
})
test('the trial link restores the board for each client, including without a preview', () => {
  for (const client of clients)
    for (const empty of [true, false]) {
      const d = initialDoc(empty)
      const link = localLink('http://127.0.0.1/#old', d, client)
      assert.equal(link.indexOf('#old'), -1)
      const restored = fromLink(new URL(link).hash)
      assert.equal(restored.client, client)
      assert.deepEqual(restored.doc.groups, d.groups)
      assert.deepEqual(restored.doc.rules, d.rules)
      assert.deepEqual(
        preview(restored.doc)
          .pool('g1')
          .map((n) => n.name),
        preview(d)
          .pool('g1')
          .map((n) => n.name),
      )
    }
  assert.equal(fromLink('#desk=invalid'), null)
})
