import { useEffect, useState } from 'react'
import { Icon } from './ui.js'
import { builtin, byId, member, modes, title, whereName } from './desk.js'
import { AddMember, Back, Choice, SelectNodes } from './Selection.jsx'

const modeList = Object.fromEntries(modes.map((name, i) => [i, name]))

function InlineName({ item, doc, rename }) {
  const [text, setText] = useState(item.name)
  const [issue, setIssue] = useState('')
  useEffect(() => {
    setText(item.name)
    setIssue('')
  }, [item.name])
  const commit = () => {
    let next = text.trim()
    if (!next || next === item.name) {
      setText(item.name)
      return
    }
    if (
      item.members &&
      (/[,=\n]/.test(next) ||
        /^(DIRECT|REJECT)$/i.test(next) ||
        doc.groups.some((g) => g.id !== item.id && g.name.toLowerCase() === next.toLowerCase()))
    ) {
      setText(item.name)
      setIssue('组名不可用，已保留原名')
      return
    }
    rename(next)
  }
  return (
    <div className="edit-name">
      <input
        aria-label="名字"
        value={text}
        placeholder="名字"
        onChange={(e) => {
          setText(e.target.value)
          setIssue('')
        }}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.nativeEvent.isComposing) return
          if (e.key === 'Enter') e.currentTarget.blur()
          if (e.key === 'Escape' && text !== item.name) {
            e.stopPropagation()
            setText(item.name)
          }
        }}
      />
      {issue && (
        <span className="name-error" role="status">
          {issue}
        </span>
      )}
    </div>
  )
}

function RuleBody({ item, edit, draft, setDraft, message, addWebsite }) {
  return (
    <div className="rule-edit">
      {item.fill.map((url, i) => (
        <div key={url} className="ln">
          <span title={url}>{url.replace(/^https?:\/\//, '')}</span>
          <button className="x" aria-label={'拿掉 ' + url} onClick={() => edit((x) => x.fill.splice(i, 1))}>
            <Icon name="x" size="sm" />
          </button>
        </div>
      ))}
      <form
        onSubmit={(e) => {
          e.preventDefault()
          addWebsite(item)
        }}
      >
        <input
          className="write"
          value={draft}
          aria-label="放进去"
          placeholder="网站，或规则集地址"
          autoCapitalize="none"
          autoComplete="off"
          spellCheck="false"
          onChange={(e) => setDraft(e.target.value)}
        />
        {draft.trim() && (
          <button className="send" aria-label="添加网址">
            <Icon name="check" />
          </button>
        )}
      </form>
      {message && (
        <div className="err" role="status">
          {message}
        </div>
      )}
    </div>
  )
}

function MemberRow({ m, data, doc, choose, inspect, change, remove }) {
  const name = whereName(doc, m)
  const canFilter = !builtin(m.ref) && !byId(doc.groups, m.ref)
  const many = !builtin(m.ref) && m.ref !== 'all'
  const n = data.inspect(m).chosen.length
  return (
    <div className="m">
      {canFilter ? (
        <button className="member-name" aria-label={'编辑选取 ' + name} onClick={choose}>
          <span className="nm" title={name}>
            {name}
          </span>
          <Icon name="pencil" size={13} />
        </button>
      ) : (
        <span className="nm">{name}</span>
      )}
      {canFilter && data.all.length > 0 && (
        <button
          className="member-count"
          aria-label={'查看' + name + '的 ' + n + ' 个节点'}
          onClick={inspect}
        >
          {n} 个 <Icon name="chevR" size={14} />
        </button>
      )}
      {many && !m.where && (
        <Choice
          className="flat"
          label={name + '的加入方式'}
          value={m.flat ? 'flat' : 'whole'}
          choices={{ whole: '整组', flat: '平铺' }}
          onChange={(v) => change({ ...m, flat: v === 'flat' })}
        />
      )}
      <button className="x" aria-label={'拿掉 ' + name} onClick={remove}>
        <Icon name="x" size={14} />
      </button>
    </div>
  )
}

function Note({ item, edit }) {
  const [note, setNote] = useState(item.note)
  useEffect(() => setNote(item.note), [item.note])
  return (
    <input
      className="memo"
      aria-label="备注"
      placeholder="备注"
      value={note}
      onChange={(e) => setNote(e.target.value)}
      onBlur={() => {
        if (note.trim() !== item.note)
          edit((x) => {
            x.note = note.trim()
          })
      }}
      onKeyDown={(e) => {
        if (e.key === 'Enter' && !e.nativeEvent.isComposing) e.currentTarget.blur()
      }}
    />
  )
}

export function Editor({
  item,
  doc,
  data,
  shelf,
  edit,
  close,
  remove,
  unlink,
  retarget,
  view,
  setView,
  input,
  embedded,
  register,
}) {
  const [more, toggleMore] = useState(false)
  const group = !!item.members
  const final = byId(doc.rules, 'rest').to === item.id
  const goBack = () => setView(null)
  const saveMember = (m) => {
    if (view.index != null && JSON.stringify(m) === JSON.stringify(item.members[view.index]))
      return goBack()
    edit((g) => {
      if (view.index == null) g.members.push(m)
      else g.members[view.index] = m
    })
    goBack()
  }
  const fallback = item.id === 'rest'
  const cardClass =
    'card active-card ' + (group ? 'g cv-hue-' + item.hue : 'r') + (!embedded ? ' loose-edit' : '')
  const toChoose = (index, inspect = false) => setView({ page: 'select', index, inspect })
  if (view?.page === 'select')
    return (
      <div className={cardClass + ' selecting'}>
        <SelectNodes
          group={item}
          current={item.members[view.index] || member('all', true)}
          back={goBack}
          data={data}
          doc={doc}
          save={saveMember}
          register={register}
          inspect={view.inspect}
          fresh={view.index == null}
        />
      </div>
    )
  if (view?.page === 'add')
    return (
      <div className={cardClass}>
        <AddMember
          back={goBack}
          group={item}
          data={data}
          doc={doc}
          shelf={shelf}
          filter={() => toChoose(null)}
          pick={saveMember}
        />
      </div>
    )
  if (view?.page === 'target' || fallback)
    return (
      <div className={cardClass}>
        <div className="subview">
          <div className="inner-title">
            <Back label={item.name} onClick={fallback ? close : goBack} />
            <span>去向</span>
          </div>
          <div className="pick-list scroll">
            {[
              ...doc.groups.map((g) => g.id),
              ...shelf.filter((id) => id.startsWith('R:')),
              'direct',
              'reject',
            ].map((id) => (
              <button
                className="pick-line"
                key={id}
                aria-pressed={item.to === id}
                onClick={() => retarget(id)}
              >
                {title(doc, id)}
                {item.to === id && <Icon name="check" />}
              </button>
            ))}
          </div>
        </div>
      </div>
    )
  return (
    <div className={cardClass} data-editor={item.id}>
      <div className="hd">
        <InlineName
          doc={doc}
          item={item}
          rename={(v) =>
            edit((x) => {
              x.name = v
            })
          }
        />
        {group ? (
          <Choice
            label="选择方式"
            value={item.mode}
            choices={modeList}
            onChange={(v) =>
              edit((g) => {
                g.mode = Number(v)
              })
            }
          />
        ) : (
          <span className="kd">规则集</span>
        )}
        <button className="x close-card" aria-label="收起" onClick={close}>
          <Icon name="x" />
        </button>
      </div>
      <div className="bd">
        {group ? (
          <>
            {item.members.length > 0 && (
              <div className="mem">
                {item.members.map((m, i) => (
                  <MemberRow
                    key={i}
                    doc={doc}
                    data={data}
                    m={m}
                    choose={() => toChoose(i)}
                    inspect={() => toChoose(i, true)}
                    change={(next) =>
                      edit((g) => {
                        g.members[i] = next
                      })
                    }
                    remove={() => edit((g) => g.members.splice(i, 1))}
                  />
                ))}
              </div>
            )}
          </>
        ) : (
          <RuleBody item={item} edit={edit} {...input} />
        )}
        {(item.note || more) && <Note item={item} edit={edit} />}
        <div className="actions">
          {group ? (
            <button className="text-link" onClick={() => setView({ page: 'add' })}>
              <Icon name="plus" size={14} />
              添加成员
            </button>
          ) : (
            <button className="text-link" onClick={() => setView({ page: 'target' })}>
              <Icon name="arrowR" size={15} />
              {item.to ? '改去向' : '选择去向'}
            </button>
          )}
          <button className="more" aria-expanded={more} onClick={() => toggleMore(!more)}>
            {more ? '收起更多' : '更多'}
          </button>
        </div>
        {more && (
          <div className="actions advanced">
            {!group && item.to && <button onClick={unlink}>断开</button>}
            {!final && <button onClick={remove}>删掉{group ? '策略组' : '规则集'}</button>}
          </div>
        )}
      </div>
    </div>
  )
}
