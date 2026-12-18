import { useState, useMemo, useEffect } from 'react'
import { PanelLeft, Undo2, Redo2, ArrowUpRight, ScanSearch, Check, Plus } from 'lucide-react'
import { MatchPage, cleanRun } from './MatchPage.jsx'
import { newPlan, decodePlan, sample, policyInfo, ruleTitle } from './model.js'
import { Sidebar, useNavigation } from './Sidebar.jsx'
import { RuleList } from './RuleList.jsx'
import { SubscriptionsPage, newSubscription } from './Subscriptions.jsx'
import { Panels, SettingsPage } from './Panels.jsx'
import './styles.css'
import './match.css'

function load() {
  const hash = location.hash
  if (hash.startsWith('#flow=')) {
    const state = decodePlan(hash.slice(6))
    if (state) return state
  }
  return {
    plan: newPlan(new URLSearchParams(location.search).get('start') === 'blank'),
    client: 'Surge',
    invalid: hash.startsWith('#flow='),
  }
}

export function App() {
  const [initial] = useState(load)
  const [{ plan, past, future }, setHistory] = useState({ plan: initial.plan, past: [], future: [] })
  const [client, setClient] = useState(initial.client)
  const [drafts, setDrafts] = useState(() => new Map())
  const [panel, setPanel] = useState(null)
  const [run, update] = useState(cleanRun)
  const [located, mark] = useState(null)
  const [message, setMessage] = useState(null)
  const nav = useNavigation()
  function addSubscription() {
    nav.navigate('subscriptions')
    if (!drafts.has(null)) setDrafts(new Map(drafts).set(null, newSubscription(plan, client)))
  }
  const toggleMatch = (id = null) => {
    mark(id)
    nav.navigate(nav.page === 'match' ? 'plan' : 'match')
  }
  useEffect(() => {
    if (!located) return
    const t = setTimeout(() => mark(null), 3200)
    return () => clearTimeout(t)
  }, [located])
  useEffect(() => {
    document.title =
      'Convertor · ' +
      { plan: '分流规则', match: '规则匹配', subscriptions: '订阅', settings: '设置' }[nav.page]
    setMessage(null)
  }, [nav.page])
  const nodes = useMemo(() => sample(plan, client), [plan, client])
  function notify(text) {
    setMessage({ text })
  }
  useEffect(() => {
    if (!message) return
    const id = setTimeout(() => setMessage(null), 2200)
    return () => clearTimeout(id)
  }, [message])
  function edit(next, text) {
    if (panel?.type === 'plan') setDrafts(new Map())
    if (JSON.stringify(next) === JSON.stringify(plan)) {
      setPanel(null)
      return
    }
    setHistory((s) => ({ plan: next, past: [...s.past.slice(-59), s.plan], future: [] }))
    setPanel(null)
    if (text) notify(text)
  }
  function travel(forward) {
    setHistory((s) => {
      const from = forward ? s.future : s.past
      if (!from.length) return s
      return forward
        ? { plan: from.at(-1), past: [...s.past, s.plan], future: from.slice(0, -1) }
        : { plan: from.at(-1), past: from.slice(0, -1), future: [...s.future, s.plan] }
    })
    setMessage(null)
  }
  function assign(id, target) {
    const g = policyInfo(plan, target, nodes)
    if (!g) return
    const rule = plan.rules.find((r) => r.id === id)
    edit(
      { ...plan, rules: plan.rules.map((r) => (r.id === id ? { ...r, target } : r)) },
      ruleTitle(plan, rule) + ' 已改用' + g.name,
    )
  }
  function open(args) {
    setMessage(null)
    const box = args.el?.getBoundingClientRect()
    setPanel({
      ...args,
      anchor: args.anchor || (box ? { x: box.left + box.width / 2, y: box.bottom, top: box.top } : null),
    })
  }
  function close() {
    setPanel(null)
    if (panel?.el?.isConnected) panel.el.focus({ preventScroll: true })
  }
  useEffect(() => {
    if (initial.invalid) notify('无法还原链接，已打开示例方案')
    const changed = () => {
      const next = load()
      if (next.invalid) {
        notify('链接不完整')
        return
      }
      setHistory({ plan: next.plan, past: [], future: [] })
      setClient(next.client)
      setDrafts(new Map())
      setPanel(null)
      update(cleanRun())
      mark(null)
    }
    window.addEventListener('hashchange', changed)
    return () => window.removeEventListener('hashchange', changed)
  }, [])
  useEffect(() => {
    function keys(e) {
      if (e.isComposing || panel || nav.drawer) return
      if (e.target.matches('input,textarea,select,[contenteditable]')) return
      const mod = e.ctrlKey || e.metaKey
      if (mod && e.key.toLowerCase() === 'z') {
        e.preventDefault()
        travel(e.shiftKey)
      }
      if (e.key === '/' || (mod && e.key.toLowerCase() === 'k')) {
        e.preventDefault()
        if (nav.page !== 'match') nav.navigate('match')
        else document.getElementById('match-target')?.focus()
      }
      if (e.key === 'Escape' && nav.page === 'match') nav.navigate('plan')
    }
    document.addEventListener('keydown', keys)
    return () => document.removeEventListener('keydown', keys)
  }, [panel, nav.drawer, nav.page])
  return (
    <>
      <div className={'workspace' + (nav.visible && !nav.narrow ? ' with-sidebar' : '')}>
        <Sidebar
          nav={nav}
          name={plan.name}
          open={open}
          count={plan.sources.filter((s) => !s.custom).length}
        />
        <div className="work-area">
          <header className="topbar">
            <button
              className="icon panel-toggle"
              title={nav.visible ? '收起侧边栏' : '展开侧边栏'}
              aria-label={nav.visible ? '收起侧边栏' : '展开侧边栏'}
              aria-controls="workspace-nav"
              aria-expanded={nav.visible}
              onClick={nav.toggle}
            >
              <PanelLeft />
            </button>
            <div className="tools">
              <div className="history">
                <button
                  disabled={!past.length}
                  aria-label="撤销"
                  className="icon"
                  title="撤销  ⌘ Z"
                  onClick={() => travel(false)}
                >
                  <Undo2 />
                </button>
                <button
                  disabled={!future.length}
                  aria-label="重做"
                  className="icon"
                  title="重做  ⇧ ⌘ Z"
                  onClick={() => travel(true)}
                >
                  <Redo2 />
                </button>
              </div>
              <button
                aria-label="规则匹配"
                aria-pressed={nav.page === 'match'}
                className={'match-trigger' + (nav.page === 'match' ? ' on' : '')}
                title="规则匹配  /"
                onClick={() => toggleMatch()}
              >
                <ScanSearch size={18} />
                <span>规则匹配</span>
              </button>
              <button
                className="primary export"
                onClick={(e) => open({ type: 'export', el: e.currentTarget })}
              >
                导出
                <ArrowUpRight strokeWidth={2.1} size={17} />
              </button>
            </div>
          </header>
          <main
            id="content"
            aria-label={
              { plan: '方案', match: '规则匹配', subscriptions: '订阅', settings: '设置' }[nav.page]
            }
          >
            {nav.page === 'match' ? (
              <MatchPage {...{ run, update, plan, nodes, open }} back={toggleMatch} />
            ) : nav.page === 'subscriptions' ? (
              <SubscriptionsPage
                {...{ plan, open, edit, client, notify, drafts, setDrafts, addSubscription }}
              />
            ) : nav.page === 'settings' ? (
              <SettingsPage plan={plan} client={client} setClient={setClient} edit={edit} />
            ) : (
              <>
                <div className="titlebar">
                  <h1>分流规则</h1>
                  <button className="secondary add-rule" onClick={() => open({ type: 'rule' })}>
                    <Plus size={16} />
                    添加规则集
                  </button>
                </div>
                {!plan.sources.length && (
                  <div className="empty-prompt">
                    <div>
                      <strong>添加第一份订阅</strong>
                      <p>可先编排分流，接入订阅后再看节点。</p>
                    </div>
                    <button className="secondary" onClick={addSubscription}>
                      <Plus size={17} />
                      添加订阅
                    </button>
                  </div>
                )}
                <RuleList
                  plan={plan}
                  open={open}
                  edit={edit}
                  nodes={nodes}
                  match={located}
                  selected={panel?.id}
                />
              </>
            )}
          </main>
        </div>
      </div>
      {message && (
        <div className="toast" role="status">
          <Check size={16} />
          {message.text}
        </div>
      )}
      {panel && (
        <Panels
          key={panel.type + panel.id}
          {...{ panel, plan, open, edit, close, client, setClient, assign, nodes, notify }}
          hasSubscriptionDraft={drafts.has(null) || plan.sources.some((source) => drafts.has(source))}
        />
      )}
    </>
  )
}
