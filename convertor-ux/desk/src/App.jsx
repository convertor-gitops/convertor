import { useEffect, useMemo, useRef, useState } from 'react'
import { Button, Icon, IconButton } from './ui.js'
import {
  builtin,
  byId,
  connect,
  initialDoc,
  looseObjects,
  materials,
  member,
  newGroup,
  newRule,
  nextHue,
  object,
  pairing,
  placeRow,
  preview,
  remove,
  rowsOf,
  title,
} from './desk.js'
import { fromLink, importNodes } from './transfer.js'
import { Subscriptions, Export } from './Transfers.jsx'
import { AtRoute } from './AtRoute.jsx'
import { Editor } from './Editor.jsx'
import { Search } from './Search.jsx'
import { useGestures, useMovement } from './gestures.js'

const params = new URLSearchParams(location.search)
const theme = params.get('theme') === 'dark' ? 'dark' : 'light'
const blank = params.get('start') === 'blank'
const makeId = () => crypto.randomUUID()
const fromKeyboard = (fn) => (e) => {
  if (e.target === e.currentTarget && !e.nativeEvent.isComposing && (e.key === 'Enter' || e.key === ' ')) {
    e.preventDefault()
    fn()
  }
}
function validWebsite(v) {
  if (/^[a-z0-9-]+(?:\.[a-z0-9-]+)+$/i.test(v)) return true
  try {
    return /^https?:\/\/\S+$/i.test(v) && !!new URL(v).hostname
  } catch {
    return false
  }
}
export function App() {
  const root = useRef(),
    ask = useRef(),
    fileInput = useRef(),
    selection = useRef(null)
  const [initial] = useState(() => fromLink(location.hash) ?? { doc: initialDoc(blank), client: 'Surge' })
  const [{ doc, past }, setHistory] = useState(() => ({ doc: initial.doc, past: [] }))
  const [hand, setHand] = useState(null)
  const [origin, setOrigin] = useState(null)
  const [view, setView] = useState(null)
  const [q, setQ] = useState('')
  const [draft, setDraftText] = useState('')
  const [client, setClient] = useState(initial.client)
  const [pop, setPop] = useState(null)
  const [message, setMessage] = useState('')
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const blocked = () => {
    if (!selection.current?.dirty) return false
    setNotice('请先完成或取消选取')
    return true
  }
  const data = useMemo(() => preview(doc), [doc])
  const shelf = useMemo(() => materials(doc, data.all), [doc, data])
  const loose = looseObjects(doc, shelf)
  const rows = rowsOf(doc)
  const activeRule = byId(doc.rules, hand)
  const activeGroup = byId(doc.groups, hand)
  const activeRow =
    rows.find((w) => w.id === origin && (w.to === hand || w.rules.some((r) => r.id === hand))) ??
    rows.find((w) => w.to === hand || w.rules.some((r) => r.id === hand))

  useEffect(() => {
    if (!notice) return
    const timer = setTimeout(() => setNotice(''), 2300)
    return () => clearTimeout(timer)
  }, [notice])
  useEffect(() => {
    const restore = () => {
      const entry = fromLink(location.hash)
      if (!entry) return
      setHistory({ doc: entry.doc, past: [] })
      setClient(entry.client)
      hold(null)
    }
    window.addEventListener('hashchange', restore)
    return () => window.removeEventListener('hashchange', restore)
  }, [])

  function commit(change) {
    setHistory((previous) => {
      const next = structuredClone(previous.doc)
      change(next)
      return { doc: next, past: [...previous.past.slice(-49), previous.doc] }
    })
  }
  function hold(id, row = null) {
    setHand(id)
    setView(null)
    setOrigin(row)
    setPop(null)
    setQ('')
    setDraftText('')
    setError('')
    setMessage('')
    setNotice('')
  }
  function undo() {
    if (!past.length) return
    setHistory({ doc: past.at(-1), past: past.slice(0, -1) })
    hold(null)
  }
  function editCurrent(fn) {
    commit((d) => {
      const it = object(d, hand)
      if (it) fn(it)
    })
  }
  function addWebsite(rule) {
    const v = draft.trim()
    if (!v) return
    if (!validWebsite(v)) return setMessage('请填写网站域名或规则集链接')
    if (!rule.fill.includes(v)) commit((d) => byId(d.rules, rule.id).fill.push(v))
    setDraftText('')
    setMessage('')
  }
  function add(kind, name) {
    if (blocked()) return
    const id = makeId()
    commit((d) => {
      if (kind === 'group') d.groups.push(newGroup(id, name, nextHue(d)))
      else d.rules.splice(d.rules.length - 1, 0, newRule(id, name))
    })
    hold(id)
  }
  function join(pair) {
    if (pair.rule) {
      const v = pair.rule === hand ? draft.trim() : ''
      if (v && !validWebsite(v)) {
        setView(null)
        setMessage('请填写网站域名或规则集链接')
        return
      }
      commit((d) => {
        const r = byId(d.rules, pair.rule)
        if (v && !r.fill.includes(v)) r.fill.push(v)
        connect(d, pair.rule, pair.target)
      })
      hold(null)
      flash(pair.rule)
    } else {
      commit((d) => byId(d.groups, pair.group).members.push(member(pair.child, pair.child === 'all')))
      hold(pair.group)
    }
  }
  function flash(id) {
    requestAnimationFrame(() => {
      const target = [...root.current.querySelectorAll('[data-motion]')].find(
        (el) => el.dataset.motion === id,
      )
      if (!target) return
      target.scrollIntoView({ block: 'nearest', inline: 'nearest' })
      if (!matchMedia('(prefers-reduced-motion: reduce)').matches)
        target
          .closest('.line')
          ?.animate([{ backgroundColor: 'var(--violet-soft)' }, { backgroundColor: 'var(--surface)' }], {
            duration: 900,
          })
    })
  }
  function tap(id, row = null) {
    if (blocked()) return
    const pair = view?.page === 'select' ? null : pairing(doc, hand, id)
    if (pair && !(row && !activeRule)) return join(pair)
    if (hand === id && (!row || row === activeRow?.id)) return hold(null)
    if (builtin(id) && row) {
      const w = rows.find((o) => o.id === row)
      if (w.rules.length === 1) {
        hold(w.rules[0].id, row)
        setView({ page: 'target' })
      } else {
        hold(w.rules[0].id, row)
      }
      return
    }
    hold(id, row)
  }
  function openPop(name) {
    const next = pop === name ? null : name
    hold(null)
    setPop(next)
  }
  function escape() {
    if (selection.current) selection.current.back()
    else if (view) setView(null)
    else if (hand || pop || q) hold(null)
    else ask.current?.focus()
  }
  useEffect(() => {
    const globalKey = (e) => {
      if (e.target === document.body) keyEvent(e)
    }
    document.addEventListener('keydown', globalKey)
    return () => document.removeEventListener('keydown', globalKey)
  })
  function keyEvent(e) {
    if (e.nativeEvent?.isComposing || e.isComposing) return
    if (e.key === 'Escape') {
      e.preventDefault()
      escape()
    }
    if (e.target.matches('input,textarea,select')) return
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
      e.preventDefault()
      if (!blocked()) undo()
    }
    if (e.key === '/' && !e.metaKey) {
      e.preventDefault()
      ask.current?.focus()
    }
  }
  function addNodes(name, nodes) {
    const id = makeId()
    commit((d) => {
      const mine = name === '我的节点' && d.sources.find((s) => s.name === name)
      if (mine) mine.nodes.push(...nodes)
      else d.sources.push({ id, name, nodes })
    })
  }
  async function readFile(file) {
    if (!file || blocked()) return
    hold(null)
    setPop('subs')
    try {
      const nodes = importNodes(await file.text())
      if (!nodes.length) return setError('文件里没有可识别的节点')
      addNodes(file.name, nodes)
    } catch {
      setError('读不了这个文件')
    }
  }

  const { begin, capture, drag } = useGestures({ root, doc, commit, join, hold })
  useMovement(root, doc)

  useEffect(() => {
    if (!hand) return
    const pane = root.current.querySelector('.draft-editor, .ready.expanded, .way .on-hand')
    if (pane) pane.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [hand, view, origin])

  function itemProps(id, cls, row = null, interactive = true) {
    const interaction = drag
      ? !drag.reorder && pairing(doc, drag.id, id, true)
      : view?.page !== 'select' && (!row || activeRule) && pairing(doc, hand, id)
    const on = hand === id && (!row || row === activeRow?.id)
    return {
      className: [
        cls,
        interaction ? 'can' : '',
        on ? 'on-hand' : '',
        drag?.over === id ? 'over' : '',
        drag?.id === id && !drag.reorder ? 'gone' : '',
      ].join(' '),
      'data-drop': id,
      'data-motion':
        row && rows.find((w) => w.to === id)?.id !== row && !byId(doc.rules, id) ? 'target-' + row : id,
      'data-intent': interaction?.label || '',
      ...(interactive && {
        role: 'button',
        tabIndex: 0,
        'aria-expanded': on,
        onPointerDown: (e) => {
          if (view?.page !== 'select') begin(e, id)
        },
        onClick: () => tap(id, row),
        onKeyDown: fromKeyboard(() => tap(id, row)),
      }),
    }
  }
  function editor(item, embedded) {
    return (
      <div
        className={'editor-wrap ' + (embedded ? 'floating-editor' : 'draft-editor')}
        key={item.id}
        data-drop={item.id}
        data-motion={embedded ? undefined : item.id}
        onPointerDown={(e) => {
          if (!embedded && !view && e.target.closest('.hd')) begin(e, item.id)
        }}
      >
        <Editor
          item={item}
          embedded={embedded}
          doc={doc}
          data={data}
          shelf={shelf}
          edit={editCurrent}
          view={view}
          setView={setView}
          close={() => hold(null)}
          register={selection}
          remove={() => {
            commit((d) => remove(d, item.id))
            hold(null)
          }}
          unlink={() => {
            commit((d) => {
              byId(d.rules, item.id).to = null
            })
            hold(item.id)
          }}
          retarget={(target) => join({ rule: item.id, target })}
          input={{
            draft,
            setDraft: (v) => {
              setMessage('')
              setDraftText(v)
            },
            message,
            addWebsite,
          }}
        />
      </div>
    )
  }
  function draftCard(it) {
    if (it.id === hand) return editor(it, false)
    const g = !!it.members
    const cls = g ? 'g cv-hue-' + it.hue : 'r'
    const hollow = g ? !it.members.length : !it.fill.length
    const attrs = itemProps(it.id, 'card compact ' + cls + (hollow ? ' hollow' : ''))
    return (
      <div key={it.id} {...attrs}>
        <div className="hd">
          <span className="nm" title={it.name}>
            {it.name}
          </span>
          <span className="kd">{g ? '策略组' : '规则集'}</span>
          <span className="hint">{attrs['data-intent']}</span>
        </div>
        {it.note && (
          <div className="bd">
            <span className="slip" title={it.note}>
              {it.note}
            </span>
          </div>
        )}
      </div>
    )
  }
  function shelfItem(id) {
    const group = byId(doc.groups, id)
    const n = data.pool(id).length
    const hue = group?.hue || { direct: 'gray', reject: 'red' }[id]
    const expanded = hand === id && !group && !builtin(id)
    const attrs = itemProps(
      id,
      'ready ' + (hue ? 'tint cv-hue-' + hue : '') + (expanded ? ' expanded' : ''),
    )
    return (
      <div key={id} {...attrs}>
        <div className="row">
          <span className="nm">{title(doc, id)}</span>
          {!builtin(id) && <span className="sub">{data.all.length ? n + ' 个' : '未预览'}</span>}
          <span className="hint">{attrs['data-intent']}</span>
        </div>
        {expanded && (
          <div className="in-it scroll">
            {data.pool(id).map((node) => (
              <span key={node.key} title={node.sourceName}>
                {node.name}
              </span>
            ))}
            {!n && <span>{data.all.length ? '本次未匹配' : '还没有预览'}</span>}
          </div>
        )}
      </div>
    )
  }

  function routeLine(w, i) {
    const rest = w.id === 'rest',
      open = w === activeRow && (activeRule || activeGroup)
    const g = byId(doc.groups, w.to)
    const tone = g?.hue || { direct: 'gray', reject: 'red' }[w.to]
    const toAttrs = itemProps(w.to, 'to ' + (tone ? 'cv-hue-' + tone : 'plain'), w.id)
    const sorting = drag?.reorder && drag.id === w.id
    const insertion = drag?.reorder && drag.before === w.id && drag.offset
    function moveKey(e) {
      if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
        e.preventDefault()
        const offset = e.key === 'ArrowUp' ? -1 : 1
        if (i + offset < 0 || i + offset >= rows.length - 1) return
        commit((d) => placeRow(d, w.id, offset))
        hold(null)
      }
    }
    return (
      <div
        className={'line' + (rest ? ' last' : '') + (sorting ? ' gone' : '') + (insertion ? ' insert' : '')}
        key={w.id}
        data-row={w.id}
      >
        <div className="way">
          {rest ? (
            <span />
          ) : (
            <span
              className="grip"
              tabIndex={0}
              role="slider"
              aria-valuemin={1}
              aria-valuemax={rows.length - 1}
              aria-valuenow={i + 1}
              aria-label={w.rules.map((r) => r.name).join('、') + '的优先级'}
              title="拖动，或用上下键调整顺序"
              onPointerDown={(e) => begin(e, w.id, true)}
              onKeyDown={moveKey}
            >
              {i + 1}
            </span>
          )}
          <div className="tk from">
            {w.rules.map((r) => (
              <div
                key={r.id}
                {...itemProps(r.id, 'rs' + (rest ? ' rest' : '') + (!r.fill.length ? ' hollow' : ''), w.id)}
              >
                <div className="row">
                  <span className="nm">{r.name}</span>
                  {r.note && (
                    <span className="slip" title={r.note}>
                      {r.note}
                    </span>
                  )}
                </div>
              </div>
            ))}
          </div>
          <span className="arrow">
            <Icon name="arrowR" size="sm" />
          </span>
          <div className="tk dest">
            <div {...toAttrs}>
              <div className="row">
                <span className="nm">{title(doc, w.to)}</span>
                <span className="hint">{toAttrs['data-intent']}</span>
              </div>
            </div>
          </div>
        </div>
        {open && (
          <AtRoute
            group={!!activeGroup}
            close={() => {
              if (!selection.current?.dirty) hold(null)
            }}
          >
            {editor(activeGroup || activeRule, true)}
          </AtRoute>
        )}
      </div>
    )
  }
  const extraGroup = activeGroup && !activeRow && shelf.includes(hand)
  const pending = extraGroup ? [activeGroup, ...loose] : loose
  return (
    <div
      ref={root}
      className={'c' + (drag ? ' held' : '')}
      data-theme={theme}
      onKeyDown={keyEvent}
      onClickCapture={(e) => {
        capture(e)
        if (!e.target.closest('.editor-wrap') && blocked()) {
          e.preventDefault()
          e.stopPropagation()
        }
      }}
      onPointerDownCapture={(e) => {
        if (!e.target.closest('.editor-wrap') && selection.current?.dirty) {
          e.preventDefault()
          e.stopPropagation()
        }
      }}
      onPointerDown={(e) => {
        if (pop && !e.target.closest('.pop,.head')) setPop(null)
        if (!e.target.closest('.editor-wrap,.pop,.head,.ask,[data-drop],button,input,label,select,.grip')) {
          if (!selection.current?.dirty) hold(null)
        }
      }}
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => {
        e.preventDefault()
        readFile(e.dataTransfer.files[0])
      }}
    >
      <header className="head">
        <span className="wm">Convertor</span>
        <IconButton label="撤销" icon="undo" tip="撤销" disabled={!past.length} onClick={undo} />
        <Button aria-expanded={pop === 'subs'} onClick={() => openPop('subs')}>
          订阅
        </Button>
        <Button tone="violet" aria-expanded={pop === 'export'} onClick={() => openPop('export')}>
          导出
        </Button>
      </header>
      <input
        type="file"
        hidden
        ref={fileInput}
        onChange={(e) => {
          readFile(e.target.files[0])
          e.target.value = ''
        }}
      />
      {pop === 'subs' && (
        <Subscriptions
          doc={doc}
          commit={commit}
          uid={makeId}
          fileRef={fileInput}
          addNodes={addNodes}
          error={error}
          setError={setError}
        />
      )}
      {pop === 'export' && (
        <Export doc={doc} client={client} setClient={setClient} loose={loose} data={data} />
      )}
      <div className="page">
        <aside className="shelf scroll" aria-label="可用的成员和去向">
          {!doc.sources.length && (
            <button className="start-source" onClick={() => openPop('subs')}>
              <Icon name="plus" />
              添加订阅
            </button>
          )}
          {shelf.map(shelfItem)}
        </aside>
        <main className="main">
          <Search
            doc={doc}
            shelf={shelf}
            hand={hand}
            hold={hold}
            tap={tap}
            add={add}
            inputRef={ask}
            q={q}
            setQ={setQ}
            closePop={() => setPop(null)}
          />
          {!!pending.length && (
            <section className="bench scroll" aria-label="未连接的草稿">
              {pending.map(draftCard)}
            </section>
          )}
          <section className="routes scroll" aria-label="分流顺序">
            {rows.map(routeLine)}
          </section>
        </main>
      </div>
      {drag && (
        <div className="ghost" style={{ left: drag.x - 30, top: drag.y - 23 }}>
          {drag.reorder
            ? rows
                .find((w) => w.id === drag.id)
                ?.rules.map((r) => r.name)
                .join('、')
            : title(doc, drag.id)}
        </div>
      )}
      {notice && (
        <div className="snack" role="status">
          {notice}
        </div>
      )}
    </div>
  )
}
