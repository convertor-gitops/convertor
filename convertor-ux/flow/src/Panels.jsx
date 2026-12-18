import { CustomNode } from './CustomNode.jsx'
import { SourcePreview } from './Subscriptions.jsx'
import './subscriptions.css'
import { useState } from 'react'
import {
  FilePlus2,
  RotateCcw,
  Tags,
  Plus,
  Layers,
  Copy,
  Check,
  ArrowUpRight,
  Tag,
  Download,
} from 'lucide-react'
import { Sheet, Head, Commit, Details, Select, Note, enter } from './controls.jsx'
import { PolicyPicker } from './PolicyPicker.jsx'
import { DestinationSymbol } from './icons.jsx'
import { Choose, Order, RuleEditor, GroupEditor } from './Editors.jsx'
import { Criteria, Members, ResultsButton } from './Criteria.jsx'
import {
  newPlan,
  publicPlan,
  row,
  groupUsers,
  getService,
  uid,
  clients,
  validExpr,
  all,
  atom,
  summary,
  references,
  evaluate,
  encodePlan,
} from './model.js'
import './panels.css'

function PlanMenu({ open, plan, edit }) {
  return (
    <>
      <button className="menu-row" onClick={() => open({ type: 'groups' })}>
        <Layers />
        策略组
      </button>
      <button className="menu-row" onClick={() => open({ type: 'tags' })}>
        <Tags />
        节点标签
      </button>
      <div className="divider" />
      <button className="menu-row" onClick={() => edit(newPlan(true), '已新建空白方案，可撤销')}>
        <FilePlus2 />
        新建空白方案
      </button>
      <button className="menu-row" onClick={() => edit(newPlan(), '已载入示例，可撤销')}>
        <RotateCcw />
        载入示例方案
      </button>
    </>
  )
}
export function SettingsPage({ plan, edit, client, setClient }) {
  function save(e) {
    const name = e.currentTarget.value.trim()
    if (!name || name === plan.name) {
      e.currentTarget.value = plan.name
      return
    }
    edit({ ...plan, name }, '已更新方案名称')
  }
  return (
    <>
      <div className="titlebar">
        <h1>设置</h1>
      </div>
      <div className="preferences">
        <label className="preference">
          方案名称
          <input
            key={plan.name}
            aria-label="方案名称"
            className="input"
            maxLength={48}
            defaultValue={plan.name}
            onBlur={save}
            onKeyDown={(e) => {
              if (e.nativeEvent.isComposing) return
              if (e.key === 'Escape') e.currentTarget.value = plan.name
              if (e.key === 'Enter' || e.key === 'Escape') e.currentTarget.blur()
            }}
          />
        </label>
        <div className="preference">
          导出客户端
          <Select label="导出客户端" value={client} onChange={setClient} options={clients} />
        </div>
      </div>
    </>
  )
}
function Groups({ plan, open, close }) {
  return (
    <>
      <Head title="策略组" close={close} />
      <div className="sheet-body">
        <div>
          {plan.groups.map((g) => (
            <Details
              key={g.id}
              icon={<DestinationSymbol group={g} small />}
              title={g.name}
              action={() => open({ type: 'group', id: g.id })}
            >
              <span className="micro">{groupUsers(plan, g).length} 处引用</span>
            </Details>
          ))}
        </div>
        <button className="subtle" onClick={() => open({ type: 'group' })}>
          <Plus size={16} />
          新建策略组
        </button>
      </div>
    </>
  )
}
function TagsPanel({ plan, nodes, close, edit }) {
  const [tag, change] = useState(null)
  const [check, show] = useState(false)
  const [issue, warn] = useState('')
  if (!tag)
    return (
      <>
        <Head title="节点标签" icon={<Tags size={21} />} close={close} />
        <div className="sheet-body">
          <p className="info">按条件给节点打标签，策略组可以用标签选取成员。</p>
          {plan.tags.map((t) => (
            <Details
              key={t.id}
              title={t.name}
              subtitle={summary(t.where, plan)}
              icon={<Tag size={17} />}
              action={() => change(t)}
            />
          ))}
          <button className="subtle" onClick={() => change({ name: '', id: uid(), where: all([atom()]) })}>
            <Plus size={16} />
            新建标签
          </button>
        </div>
      </>
    )
  const existing = plan.tags.some((t) => t.id === tag.id)
  const valid = validExpr(tag.where)
  const result = valid ? evaluate(nodes, tag.where) : null
  const used = plan.groups.filter((g) => g.where && g.includeNodes && references(g.where, 'tag', tag.id))
  function save() {
    if (plan.tags.some((t) => t.id !== tag.id && t.name === tag.name.trim()))
      return warn('这个标签已经存在。')
    const next = { ...tag, name: tag.name.trim() }
    edit(
      {
        ...plan,
        tags: existing ? plan.tags.map((t) => (t.id === tag.id ? next : t)) : [...plan.tags, next],
      },
      '已更新节点标签',
    )
  }
  if (check)
    return (
      <>
        <Head
          title={tag.name + ' · ' + result.included.length + ' 个节点'}
          back={() => show(false)}
          close={close}
        />
        <div className="sheet-body">
          <Members result={result} plan={plan} />
        </div>
      </>
    )
  return (
    <>
      <Head
        title={existing ? '编辑标签' : '新建标签'}
        close={close}
        back={() => {
          change(null)
          warn('')
        }}
      />
      <div className="sheet-body">
        <input
          className="input"
          data-start
          placeholder="标签名称"
          maxLength={24}
          aria-label="标签名称"
          value={tag.name}
          onChange={(e) => change({ ...tag, name: e.target.value })}
        />
        <Note>{issue}</Note>
        <Criteria plan={plan} where={tag.where} tagging change={(where) => change({ ...tag, where })} />
        <ResultsButton action={() => show(true)} nodes={nodes} result={result} valid={valid} />
        {!!used.length && (
          <p className="micro">正在用于{used.map((g) => '「' + g.name + '」').join('、')}</p>
        )}
      </div>
      <Commit
        close={close}
        disabled={!valid || !tag.name.trim()}
        save={save}
        remove={
          existing && !used.length
            ? () => edit({ ...plan, tags: plan.tags.filter((t) => t.id !== tag.id) }, '已删除标签')
            : null
        }
      />
    </>
  )
}

function ExportPanel({ plan, nodes, client, setClient, close, hasSubscriptionDraft }) {
  const [copied, setDone] = useState(false)
  const [includePrivate, allowPrivate] = useState(false)
  const privateFields = plan.sources.some(
    (s) => s.addresses || (s.custom && s.nodes.some((n) => n.params || n.extensions)),
  )
  const [fallback, setFallback] = useState('')
  const trial = location.href.split('#')[0] + '#flow=' + encodePlan(plan, client)
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(trial)
      setDone(true)
    } catch {
      setFallback(trial)
    }
  }
  const choose = (c) => {
    setDone(false)
    setFallback('')
    setClient(c)
  }
  function download() {
    const a = document.createElement('a')
    a.href = URL.createObjectURL(
      new Blob([JSON.stringify({ plan: includePrivate ? plan : publicPlan(plan), client }, null, 2)], {
        type: 'application/json',
      }),
    )
    a.download = plan.name + '.json'
    a.click()
    setTimeout(() => URL.revokeObjectURL(a.href), 750)
  }
  return (
    <>
      <Head title={'导出「' + plan.name + '」'} icon={<ArrowUpRight size={21} />} close={close} />
      <div className="sheet-body">
        <div className="segmented">
          {clients.map((c) => (
            <button key={c} onClick={() => choose(c)} aria-pressed={c === client}>
              {c}
            </button>
          ))}
        </div>
        <p className="info">
          {!nodes.length && '暂无预览。'}
          订阅地址在试用链接中只保留主机名，订阅参数、认证信息、节点凭据与追加的原生字段均会移除。暂未接入真实客户端。
        </p>
        {plan.rules.some((rule) => rule.source) && (
          <Note>试用链接和 JSON 包含规则集的完整 URL 或路径，分享前请检查私密信息。</Note>
        )}
        {hasSubscriptionDraft && <Note>订阅卡有未保存的修改，本次仅导出已保存的内容。</Note>}
        <button className="primary wide" onClick={copy}>
          {copied ? <Check size={17} /> : <Copy size={16} />}
          {copied ? '已复制' : '复制试用链接'}
        </button>
        {fallback && (
          <input
            className="input"
            value={fallback}
            readOnly
            aria-label="试用链接"
            onFocus={(e) => e.target.select()}
          />
        )}
        {privateFields && (
          <label className="check-row">
            <input
              type="checkbox"
              checked={includePrivate}
              onChange={(e) => allowPrivate(e.target.checked)}
            />
            下载的 JSON 包含完整订阅地址、请求参数、凭据和原生字段
          </label>
        )}
        <button className="subtle centered" onClick={download}>
          <Download size={16} />
          下载方案 JSON
        </button>
      </div>
    </>
  )
}
function Exception({ panel, plan, nodes, edit, close }) {
  const host = panel.domain
  function create(target) {
    const info = getService(host)
    const name = info && !plan.rules.some((r) => r.name === info[1]) ? info[1] : host
    const next = row(uid(), name, target, [host], info?.[0])
    const rules = [...plan.rules.slice(0, -1), next, plan.rules.at(-1)]
    edit({ ...plan, rules }, '单独分流 ' + host)
  }
  return (
    <>
      <Head title="单独分流" close={close} />
      <div className="sheet-body">
        <p className="info">
          为 <strong>{host}</strong> 及其子域名添加一条规则，其他流量的去向保持不变。
        </p>
        <PolicyPicker plan={plan} nodes={nodes} select={create} />
      </div>
    </>
  )
}

const screens = {
  exception: [Exception, '单独分流'],
  rule: [RuleEditor, '编辑规则集', 'object'],
  order: [Order, '匹配顺序', 'menu'],
  choose: [Choose, '更换策略', 'menu'],
  group: [GroupEditor, '策略组', 'object'],
  groups: [Groups, '策略组'],
  export: [ExportPanel, '导出方案'],
  source: [SourcePreview, '订阅预览'],
  custom: [CustomNode, '自建节点'],
  plan: [PlanMenu, '方案菜单', 'menu'],
  tags: [TagsPanel, '节点标签'],
}
export function Panels(props) {
  const { panel, close } = props
  const [Body, label, kind] = screens[panel.type]
  const title = panel.type === 'rule' && !panel.id ? '添加规则集' : label
  const anchor = panel.anchor ? { ...panel.anchor, source: panel.el?.getBoundingClientRect() } : null
  return (
    <Sheet {...{ anchor, kind, close, title, type: panel.type }}>
      <Body {...props} />
    </Sheet>
  )
}
