import { useMemo, useState } from 'react'
import {
  ChevronRight,
  Orbit,
  Cloud,
  Plus,
  Server,
  PenLine,
  Trash2,
  RefreshCw,
  Sparkles,
  Search,
} from 'lucide-react'
import { Head, Commit, Note, Select } from './controls.jsx'
import { Criteria, Members } from './Criteria.jsx'
import { SubscriptionLinks } from './SubscriptionLinks.jsx'
import {
  all,
  uid,
  exampleSource,
  references,
  proxyUsers,
  validExpr,
  nodeName,
  separators,
} from './model.js'
import { linkRows, linkHost, collectLinks, subscriptionPreview, subscriptionCards } from './subscription.js'

const previews = { nodes: '节点', groups: '策略组', rules: '规则' }

function fields(source, client) {
  return {
    source,
    name: source.name,
    rows: linkRows(source, client).map((link) => ({ ...link, key: uid() })),
    prefix: source.prefix ?? { text: '', sep: 'bar' },
    ownRules: !!source.ownRules,
    exclude: source.exclude ?? all(),
  }
}

export function newSubscription(plan, client) {
  return fields(exampleSource(uid(), '', !!plan.sources.length), client)
}

function SubscriptionCard({ card, draft, setDraft, plan, edit, open, client, notify }) {
  const original = card?.source
  const initial = useMemo(() => original && fields(original, client), [original, client])
  const { source, name, rows, prefix, ownRules, exclude } = draft ?? initial
  const [err, fail] = useState('')
  const [confirm, ask] = useState(false)
  const [updated, setUpdated] = useState(null)
  const { id } = source
  const Icon = id === 'main' ? Orbit : id === 'backup' ? Sparkles : Cloud
  const inUse = original
    ? [...plan.groups, ...plan.tags]
        .filter((s) => s.where && references(s.where, 'source', id))
        .concat(proxyUsers(plan, id))
    : []
  const host = linkHost(rows.find((row) => row.client === client)?.url)
  const current = { ...source, name: name.trim() || '新订阅', prefix, exclude, links: { [client]: host } }
  const { preview, clashes } = draft ? subscriptionCards(plan, client, current)[0] : card
  const count = preview.rules.filter((rule) => rule.own).length
  const example = nodeName(prefix, preview.nodes[0]?.rawName ?? '香港 01')
  const usage = inUse.length ? '「' + inUse.map((x) => x.name).join('」「') + '」正在使用此订阅。' : ''
  function change(patch) {
    fail('')
    ask(false)
    setDraft({ ...(draft ?? initial), ...patch })
  }
  function reset() {
    fail('')
    ask(false)
    setDraft(null)
  }
  function refresh() {
    const fresh = exampleSource(id, source.name, source.sample === 'backup')
    edit({ ...plan, sources: plan.sources.map((s) => (s === original ? { ...s, nodes: fresh.nodes } : s)) })
    notify(source.name + ' · 本地预览已更新')
    setUpdated(new Date())
  }
  function remove() {
    reset()
    edit({ ...plan, sources: plan.sources.filter((s) => s !== original) }, '已删除订阅')
  }
  function save() {
    const title = name.trim()
    if (!title) return fail('请填写订阅名称。')
    if (plan.sources.some((s) => s.name === title && s.id !== source.id))
      return fail('已有同名订阅，请换个名字。')
    const request = collectLinks(rows)
    if (request.error) return fail(request.error)
    if (!validExpr(exclude)) return fail('请补全排除条件或移除空行。')
    const next = {
      ...source,
      ...request,
      name: title,
      prefix: { ...prefix, text: prefix.text.trim() },
      ownRules,
    }
    if (exclude.terms.length) next.exclude = exclude
    else delete next.exclude
    const sources = original
      ? plan.sources.map((s) => (s.id === original.id ? next : s))
      : [...plan.sources, next]
    reset()
    edit({ ...plan, sources }, original ? '订阅已更新' : '已添加订阅')
  }

  return (
    <li
      className={'subscription-card' + (id === 'backup' ? ' alternative' : '')}
      aria-label={original?.name ?? '添加订阅'}
    >
      <div className="sub-header">
        <span className="sub-logo">
          <Icon size={24} strokeWidth={1.7} />
        </span>
        <label className="sub-name">
          <span>订阅名称</span>
          <span className="name-line">
            <input
              aria-label="订阅名称"
              maxLength={40}
              placeholder="填写订阅名称"
              autoFocus={!original}
              autoComplete="off"
              value={name}
              onChange={(e) => change({ name: e.target.value })}
            />
            <PenLine size={14} />
          </span>
        </label>
        {original && (
          <div className="sub-stats">
            {Object.entries(previews).map(([key, label]) => (
              <button
                key={key}
                aria-label={
                  '查看' +
                  current.name +
                  '的 ' +
                  preview[key].length +
                  ' ' +
                  (key === 'rules' ? '条' : '个') +
                  label
                }
                onClick={() => open({ type: 'source', id, source: current, preview: key })}
              >
                {label}
                <strong>{preview[key].length}</strong>
                <ChevronRight size={14} />
              </button>
            ))}
          </div>
        )}
        {original && (
          <div className="sub-actions">
            <button
              className="icon"
              aria-label={'刷新' + source.name + '预览'}
              disabled={!host || !!draft}
              title={
                draft
                  ? '保存后可刷新'
                  : updated
                    ? '上次刷新 ' + updated.toLocaleTimeString('zh-CN')
                    : '刷新本地预览'
              }
              onClick={refresh}
            >
              <RefreshCw key={updated?.getTime()} className={updated ? 'fresh' : ''} />
            </button>
            <button
              className="icon delete"
              disabled={!!inUse.length}
              title={usage || '删除订阅'}
              aria-label={'删除订阅 ' + source.name}
              onClick={() => ask(true)}
            >
              <Trash2 />
            </button>
          </div>
        )}
      </div>
      {confirm && (
        <div className="delete-confirm">
          <span>删除「{source.name}」？</span>
          <button className="quiet" onClick={() => ask(false)}>
            取消
          </button>
          <button className="danger" onClick={remove}>
            确认删除
          </button>
        </div>
      )}
      <div className="source-form">
        <SubscriptionLinks rows={rows} change={(rows) => change({ rows })} />
        {!rows.some((r) => r.client === client) && (
          <p className="micro">未配置 {client} 链接，暂无预览。</p>
        )}
        <section className="block">
          <div className="prefix-pair">
            <label className="field">
              节点前缀
              <input
                aria-label="节点前缀"
                className="input"
                value={prefix.text}
                placeholder="无"
                onChange={(e) => change({ prefix: { ...prefix, text: e.target.value } })}
              />
            </label>
            <div className="field">
              分隔符
              <Select
                label="分隔符"
                options={{ ...separators, space: '空格', none: '无' }}
                value={prefix.sep}
                onChange={(sep) => change({ prefix: { ...prefix, sep } })}
              />
            </div>
            <p className="micro prefix-example" aria-live="polite">
              示例　{example}
            </p>
            <label className="own-rules">
              沿用自家规则<span className="micro">{count} 条</span>
              <input
                type="checkbox"
                role="switch"
                aria-label="沿用自家规则"
                checked={ownRules}
                onChange={(e) => change({ ownRules: e.target.checked })}
              />
            </label>
          </div>
          {!!clashes.length && (
            <Note>
              撞名 {clashes.length} 个，{clashes.slice(0, 2).join('、')}
              {clashes.length > 2 && ' 等'}。可修改前缀区分。
            </Note>
          )}
        </section>
        <div className="source-choices">
          <details className="source-exclude">
            <summary>
              <ChevronRight size={16} />
              排除节点
              {!!exclude.terms.length && (
                <span className="micro">已排除 {preview.nodes.filter((n) => n.reason).length} 个</span>
              )}
            </summary>
            <Criteria excluding plan={plan} where={exclude} change={(exclude) => change({ exclude })} />
          </details>
          {usage && <span className="micro in-use">{usage}</span>}
        </div>
      </div>

      {draft && !confirm && (
        <Commit text={original ? '保存' : '添加'} save={save} close={reset} extra={<Note>{err}</Note>} />
      )}
    </li>
  )
}

export function SubscriptionsPage({
  plan,
  open,
  edit,
  client,
  notify,
  drafts,
  setDrafts,
  addSubscription,
}) {
  const cards = useMemo(() => subscriptionCards(plan, client), [plan, client])
  const manual = plan.sources.find((s) => s.custom)
  // A new subscription has no source yet. Other drafts are scoped to their
  // saved source, and remain independent while switching pages or editing a sibling.
  const adding = drafts.has(null)
  function renderCard(card) {
    const source = card?.source ?? null
    const draft = drafts.get(source)
    function setDraft(value) {
      const next = new Map(drafts)
      if (value) next.set(source, value)
      else next.delete(source)
      setDrafts(next)
    }
    return (
      <SubscriptionCard
        key={source?.id ?? 'new'}
        {...{ card, draft, setDraft, plan, edit, client, open, notify }}
      />
    )
  }
  return (
    <>
      <div className="titlebar">
        <h1>订阅</h1>
        <span className="micro sample-label">示例数据</span>
        <button className="secondary add-rule" disabled={adding} onClick={addSubscription}>
          <Plus size={16} />
          添加订阅
        </button>
      </div>
      {adding || cards.length ? (
        <ul className="sub-list">
          {adding && renderCard(null)}
          {cards.map(renderCard)}
        </ul>
      ) : (
        <p className="empty-prompt">还没有订阅，添加后即可选取节点。</p>
      )}
      <section className="personal">
        <div>
          <h2>自建节点{manual && <span className="count">{manual.nodes.length}</span>}</h2>
          <button className="subtle" onClick={() => open({ type: 'custom' })}>
            <Plus size={16} />
            添加自建节点
          </button>
        </div>
        {manual && (
          <ul className="source-rows">
            {manual.nodes.map((n) => (
              <li key={n.name}>
                <button
                  className="source-strip"
                  onClick={() =>
                    open({
                      type: 'custom',
                      name: n.name,
                      bound:
                        manual.nodes.length === 1 &&
                        [...plan.groups, ...plan.tags].some(
                          (item) => item.where && references(item.where, 'source', manual.id),
                        ),
                    })
                  }
                >
                  <span className="source-icon">
                    <Server size={18} />
                  </span>
                  <span className="personal-name">
                    <strong>{n.name}</strong>
                    <small>{n.host ? n.host + ':' + n.port : n.region}</small>
                  </span>
                  <span className="node-total">{n.protocol}</span>
                  <ChevronRight size={15} />
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </>
  )
}

export function SourcePreview({ client, plan, panel, close }) {
  const { source } = panel
  const [section, choose] = useState(panel.preview)
  const [search, filter] = useState('')
  const data = subscriptionPreview(source, client)
  const result = {
    included: data.nodes.filter((n) => !n.reason),
    excluded: data.nodes.filter((n) => n.reason),
  }
  const rules = data.rules.filter((r) =>
    [r.type, r.value, r.target].some((s) => s.toLowerCase().includes(search.trim().toLowerCase())),
  )
  return (
    <>
      <Head title={source.name + ' · ' + client} close={close} />
      <div className="sheet-body">
        <div className="segmented">
          {Object.entries(previews).map(([key, label]) => (
            <button key={key} aria-pressed={section === key} onClick={() => choose(key)}>
              {label} {data[key].length}
            </button>
          ))}
        </div>
        {!source.links[client] ? (
          <p className="micro">未配置 {client} 链接，暂无预览。</p>
        ) : section === 'nodes' ? (
          <Members result={result} plan={plan} />
        ) : section === 'groups' ? (
          <div className="source-groups">
            {data.groups.map((g) => (
              <details key={g.name}>
                <summary>
                  <ChevronRight size={16} />
                  {g.name}
                  <span className="micro">
                    {g.mode} · {g.members.length}
                  </span>
                </summary>
                {g.members.map((member, i) => (
                  <div key={i}>{member}</div>
                ))}
              </details>
            ))}
          </div>
        ) : (
          <div className="source-rules">
            <label className="filterbox">
              <Search size={16} />
              <input
                aria-label="搜索规则"
                placeholder="搜索规则或策略"
                value={search}
                onChange={(e) => filter(e.target.value)}
              />
            </label>
            {rules.map((rule, i) => (
              <div className="source-rule" key={i}>
                <div>
                  {rule.value}
                  <small>
                    {rule.type}
                    {rule.noResolve && ' · no-resolve'}
                    {rule.own && ' · 自家规则'}
                  </small>
                </div>
                <span>{rule.target}</span>
              </div>
            ))}
            {!rules.length && <p className="micro">没有匹配的规则</p>}
          </div>
        )}
      </div>
    </>
  )
}
