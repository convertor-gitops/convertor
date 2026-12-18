import { useMemo, useState } from 'react'
import { ChevronRight, Eye, EyeOff, Plus, Search, Server, X } from 'lucide-react'
import { Commit, Head, Select, Note } from './controls.jsx'
import {
  clientsForNode,
  fieldUnion,
  nodeTabs,
  nodeProtocols,
  supportedBy,
  noEndpoint,
} from './node-schema.js'
import { regionNames, uid, proxyUsers } from './model.js'
import { validServer } from './matching.js'

function Secret({ value, change, label, placeholder }) {
  const [visible, show] = useState(false)
  return (
    <div className="secret">
      <input
        className="input"
        value={value}
        spellCheck="false"
        type={visible ? 'text' : 'password'}
        autoComplete="new-password"
        aria-label={label}
        placeholder={placeholder}
        onChange={(e) => change(e.target.value)}
      />
      <button
        type="button"
        className="icon compact"
        aria-label={(visible ? '隐藏' : '显示') + label}
        onClick={() => show(!visible)}
      >
        {visible ? <EyeOff /> : <Eye />}
      </button>
    </div>
  )
}
const examples = {
  sni: 'cdn.example.com',
  alpn: 'h2, http/1.1',
  cipher: 'aes-128-gcm',
  network: 'tcp / ws / grpc',
  flow: 'xtls-rprx-vision',
  'ws-path': '/path',
  'ip-version': 'dual',
  mtu: '1420',
  ip: '10.0.0.2/32',
  ipv6: 'fd00::2/128',
}
function InputField({ field: f, value, change, tab }) {
  const alias = f.aliases[tab] || f.key
  const label = f.label
  const raw = tab === 'common' ? [...new Set(Object.values(f.aliases))].join(' / ') : alias
  const linked = f.support.filter((k) => k !== tab)
  const placeholder =
    examples[f.key] ||
    (f.kind === 'structured' ? 'JSON 或原生值' : f.kind === 'secret' ? '输入' + label : '可选')
  return (
    <div className="node-param">
      <div
        className="param-title"
        title={Object.entries(f.aliases)
          .map(([k, v]) => clientsForNode[k] + ' · ' + v)
          .join('\n')}
      >
        <span>{label}</span>
        {raw !== label && <code>{raw}</code>}
        {f.support.length === 2 && <small>与 {clientsForNode[linked[0]]} 共用</small>}
      </div>
      {f.kind === 'boolean' ? (
        <Select
          label={label}
          value={value === undefined ? '' : String(value)}
          options={{ '': '默认', true: '开启', false: '关闭' }}
          onChange={(v) => change(v === '' ? '' : v === 'true')}
        />
      ) : f.kind === 'secret' ? (
        <Secret value={value ?? ''} label={label} change={change} placeholder={placeholder} />
      ) : f.kind === 'structured' ? (
        <textarea
          rows={2}
          spellCheck="false"
          aria-label={label}
          className="input"
          value={value ?? ''}
          placeholder={placeholder}
          onChange={(e) => change(e.target.value)}
        />
      ) : (
        <input
          className="input"
          type={f.kind === 'number' ? 'number' : 'text'}
          aria-label={label}
          value={value ?? ''}
          placeholder={placeholder}
          spellCheck="false"
          onChange={(e) =>
            change(
              e.target.value === '' ? '' : f.kind === 'number' ? Number(e.target.value) : e.target.value,
            )
          }
        />
      )}
    </div>
  )
}

function NativeFields({ fields, update }) {
  const patch = (index, delta) => update(fields.map((f, i) => (i === index ? { ...f, ...delta } : f)))
  return (
    <div className="native-fields">
      {fields.map((f, i) => (
        <div className="native-pair" key={i}>
          <input
            className="input"
            aria-label="原生字段名"
            placeholder="原生字段名"
            value={f.key}
            onChange={(e) => patch(i, { key: e.target.value })}
          />
          <Secret
            value={f.value}
            change={(v) => patch(i, { value: v })}
            label="原生字段值"
            placeholder="值或 JSON"
          />
          <button
            className="icon compact"
            onClick={() => update(fields.filter((_, j) => j !== i))}
            aria-label="移除原生字段"
          >
            <X />
          </button>
        </div>
      ))}
      <button className="subtle" onClick={() => update([...fields, { key: '', value: '' }])}>
        <Plus size={15} />
        添加原生字段
      </button>
    </div>
  )
}
const defaultTab = (protocol) => (supportedBy(protocol).length === 3 ? 'common' : supportedBy(protocol)[0])
export function CustomNode({ panel, plan, close, edit }) {
  const mine = plan.sources.find((s) => s.custom)
  const original = mine?.nodes.find((n) => n.name === panel.name)
  const start = original?.protocol || 'Trojan'
  const [draft, set] = useState(() => ({
    name: original?.name || '',
    region: original?.region || '香港',
    protocol: start,
    host: original?.host || '',
    port: original?.port || '',
  }))
  const [perProtocol, store] = useState(() => ({
    [start]: {
      params: original?.params || {},
      extras: Object.fromEntries(
        Object.entries(original?.extensions || {}).map(([k, v]) => [
          k,
          Object.entries(v).map(([key, value]) => ({ key, value })),
        ]),
      ),
    },
  }))
  const [tab, select] = useState(defaultTab(start)),
    [error, fail] = useState(''),
    [query, search] = useState(''),
    [looking, look] = useState(false)
  const { protocol } = draft
  const current = perProtocol[protocol] || { params: {}, extras: {} }
  const supported = supportedBy(protocol)
  const registry = useMemo(() => fieldUnion(protocol), [protocol])
  const users = original ? proxyUsers(plan, mine.id, original.name) : []
  const hasEndpoint = !noEndpoint(protocol)
  const patch = (d) => {
    set({ ...draft, ...d })
    fail('')
  }
  function update(fields) {
    store({ ...perProtocol, [protocol]: { ...current, ...fields } })
    fail('')
  }
  function param(field, value) {
    const params = { ...current.params }
    if (value === '') delete params[field.key]
    else params[field.key] = value
    update({ params })
  }
  function switchTab(k) {
    select(k)
    search('')
    look(false)
  }
  const q = query.trim().toLowerCase()
  const visible = registry.filter((f) =>
    q
      ? [f.label, f.key, ...Object.values(f.aliases)].some((s) => s.toLowerCase().includes(q))
      : f.sections.includes(tab),
  )
  const sections = new Map()
  for (const f of visible) {
    const key = q ? f.sections.map((n) => nodeTabs[n]).join(' / ') : f.category
    if (!sections.has(key)) sections.set(key, [])
    sections.get(key).push(f)
  }
  function save() {
    const name = draft.name.trim(),
      host = draft.host.trim(),
      port = Number(draft.port)
    if (!name) return fail('请填写节点名称。')
    if (mine?.nodes.some((n) => n !== original && n.name === name))
      return fail('已有同名自建节点，请换一个名称。')
    if (hasEndpoint && !validServer(host))
      return fail('请输入服务器域名或 IP，不含协议前缀和路径。')
    if (hasEndpoint && (!Number.isInteger(port) || port < 1 || port > 65535))
      return fail('端口请输入 1 到 65535 之间的整数。')
    const extensions = {}
    for (const [client, rows] of Object.entries(current.extras)) {
      const pairs = []
      for (const f of rows) {
        const k = f.key.trim(),
          v = f.value.trim()
        if (!k && !v) continue
        const duplicate =
          registry.some((it) => it.aliases[client] === k) ||
          ['name', 'type', 'port', 'server', 'protocol', '__proto__', 'constructor', 'prototype'].includes(
            k,
          ) ||
          pairs.some(([key]) => key === k)
        if (!k || !v || duplicate) {
          switchTab(client)
          return fail(duplicate ? '原生字段名重复，请直接使用已有字段。' : '请补全原生字段的名称和值。')
        }
        pairs.push([k, v])
      }
      if (pairs.length) extensions[client] = Object.fromEntries(pairs)
    }
    const next = {
      name,
      protocol,
      region: draft.region,
      ...(hasEndpoint ? { host, port } : {}),
      params: current.params,
      ...(Object.keys(extensions).length ? { extensions } : {}),
    }
    const source = mine || { id: uid(), name: '自建节点', custom: true, links: {}, nodes: [] }
    const nodes = original ? source.nodes.map((n) => (n === original ? next : n)) : [...source.nodes, next]
    const sources = mine
      ? plan.sources.map((s) => (s === mine ? { ...source, nodes } : s))
      : [...plan.sources, { ...source, nodes }]
    const rules = plan.rules.map((r) => (users.includes(r) ? { ...r, target: { ...r.target, name } } : r))
    edit({ ...plan, sources, rules }, original ? '已更新自建节点' : '已添加自建节点')
  }
  const remove = () => {
    const nodes = mine.nodes.filter((n) => n !== original)
    const sources = nodes.length
      ? plan.sources.map((s) => (s === mine ? { ...mine, nodes } : s))
      : plan.sources.filter((s) => s !== mine)
    edit({ ...plan, sources }, '已移除自建节点')
  }
  const hasReferences = users.length > 0 || panel.bound
  return (
    <>
      <Head icon={<Server size={19} />} title={original ? '编辑自建节点' : '添加自建节点'} close={close} />
      <div className="sheet-body node-body">
        <div className="node-base">
          <label className="field">
            节点名称
            <input
              className="input"
              data-start
              placeholder="例如 东京 VPS"
              value={draft.name}
              maxLength={50}
              onChange={(e) => patch({ name: e.target.value })}
            />
          </label>
          <div className="field">
            协议
            <Select
              label="协议"
              options={nodeProtocols}
              value={protocol}
              onChange={(protocol) => {
                patch({ protocol })
                switchTab(defaultTab(protocol))
              }}
            />
          </div>
          <div className="field">
            地区
            <Select
              label="地区"
              options={regionNames}
              value={draft.region}
              onChange={(region) => patch({ region })}
            />
          </div>
        </div>
        {hasEndpoint && (
          <div className="node-base address-line">
            <label className="field">
              服务器
              <input
                aria-label="服务器"
                className="input"
                spellCheck="false"
                placeholder="域名或 IP 地址"
                value={draft.host}
                onChange={(e) => patch({ host: e.target.value })}
              />
            </label>
            <label className="field">
              端口
              <input
                className="input"
                type="number"
                min="1"
                max="65535"
                step="1"
                placeholder="443"
                value={draft.port}
                onChange={(e) => patch({ port: e.target.value })}
              />
            </label>
          </div>
        )}
        <div className="node-tabs">
          {Object.entries(nodeTabs).map(([id, label]) => (
            <button
              key={id}
              disabled={id === 'common' ? supported.length < 3 : !supported.includes(id)}
              aria-pressed={tab === id}
              onClick={() => switchTab(id)}
            >
              {label}
            </button>
          ))}
          <button
            className="icon"
            aria-label="查找所有字段"
            title="查找所有字段"
            onClick={() => {
              look(!looking)
              search('')
            }}
          >
            <Search />
          </button>
        </div>
        {looking && (
          <label className="filterbox">
            <Search size={16} />
            <input
              autoFocus
              placeholder="按字段名查找，包含全部分组"
              aria-label="字段名"
              value={query}
              onChange={(e) => search(e.target.value)}
            />
          </label>
        )}
        {supported.length !== 3 && !q && (
          <p className="micro">
            该协议在本表中适用于 {supported.map((k) => clientsForNode[k]).join('、')}。
          </p>
        )}
        <div className="field-sections" key={protocol + tab + !!q}>
          {[...sections.entries()]
            .sort(([a], [b]) =>
              q
                ? 0
                : (a === '两端共用' ? 2 : a === '连接与认证' ? -1 : 0) -
                  (b === '两端共用' ? 2 : b === '连接与认证' ? -1 : 0),
            )
            .map(([label, items], i) => {
              const rows = items.map((f) => (
                <InputField
                  key={f.key}
                  field={f}
                  tab={q ? f.sections[0] : tab}
                  value={current.params[f.key]}
                  change={(v) => param(f, v)}
                />
              ))
              if (!q && label === '连接与认证') return <div key={label}>{rows}</div>
              return (
                <details key={label} open={q || (i === 0 && label !== '连接与认证') || undefined}>
                  <summary>
                    <ChevronRight size={15} />
                    {label}
                    <small>{items.length}</small>
                  </summary>
                  {rows}
                </details>
              )
            })}
          {!visible.length && <p className="micro">{q ? '没有找到字段。' : '该协议没有其他参数。'}</p>}
          {tab !== 'common' && !q && (
            <NativeFields
              fields={current.extras[tab] || []}
              update={(rows) => update({ extras: { ...current.extras, [tab]: rows } })}
            />
          )}
        </div>
        <p className="micro">仅在本页编辑。试用链接不含凭据和手动追加的原生字段。</p>
      </div>
      <Commit
        extra={
          error ? (
            <Note>{error}</Note>
          ) : hasReferences ? (
            <span className="micro">使用中的节点，改名后同步更新引用。</span>
          ) : null
        }
        text={original ? '保存' : '添加'}
        save={save}
        close={close}
        remove={original && !hasReferences ? remove : undefined}
      />
    </>
  )
}
