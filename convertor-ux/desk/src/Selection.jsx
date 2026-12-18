import { useId, useLayoutEffect, useState } from 'react'
import { Icon } from './ui.js'
import {
  atom,
  branch,
  complete,
  evaluate,
  fields,
  negativeTests,
  operators,
  phrase,
  tests,
} from './selection.js'
import { builtin, byId, canAdd, member, title } from './desk.js'

export function Choice({ label, value, choices, onChange, className = '' }) {
  return (
    <label className={'choice ' + className}>
      <span>{choices[value] ?? value}</span>
      <Icon name="chevD" size={13} />
      <select aria-label={label} value={value} onChange={(e) => onChange(e.target.value)}>
        {Object.entries(choices).map(([v, display]) => (
          <option key={v} value={v}>
            {display}
          </option>
        ))}
      </select>
    </label>
  )
}
export function Back({ label, onClick }) {
  return (
    <button className="back" onClick={onClick}>
      <Icon name="chevL" size={17} />
      <span>{label}</span>
    </button>
  )
}
const unique = (values) => Object.fromEntries([...new Set(values)].filter(Boolean).map((v) => [v, v]))
function Criterion({ criterion: c, update, data, doc, remove }) {
  const options = {}
  for (const op of operators(c.field)) {
    options[op] = tests[op]
    options['!' + op] = negativeTests[op]
  }
  const id = useId()
  let suggested = []
  if (c.field === 'tag') suggested = data.all.flatMap((n) => n.tags)
  if (c.field === 'protocol' || c.field === 'region') suggested = data.all.map((n) => n[c.field])
  const isSource = c.field === 'source'
  const isPick = ['protocol', 'region', 'tag'].includes(c.field)
  const sources = Object.fromEntries(doc.sources.map((s) => [s.id, s.name]))
  if (isSource && c.value && !sources[c.value]) sources[c.value] = '已移除的订阅'
  return (
    <div className="clause">
      <Choice label="选择字段" value={c.field} choices={fields} onChange={(field) => update(atom(field))} />
      <Choice
        label="匹配方式"
        value={(c.not ? '!' : '') + c.test}
        choices={options}
        onChange={(v) => update({ ...c, not: v.startsWith('!'), test: v.replace('!', '') })}
      />
      {isSource ? (
        <Choice
          label="选择订阅源"
          className="value"
          value={c.value}
          choices={{ '': '选择订阅', ...sources }}
          onChange={(value) => update({ ...c, value })}
        />
      ) : (
        <>
          <input
            className="literal"
            aria-label={fields[c.field] + '条件值'}
            value={c.value}
            list={isPick ? id : undefined}
            inputMode={c.field === 'port' ? 'numeric' : undefined}
            placeholder={c.test === 'one' ? '逗号分隔' : isPick ? '选择或输入' : '输入内容'}
            onChange={(e) => update({ ...c, value: e.target.value })}
          />
          {isPick && (
            <datalist id={id}>
              {Object.keys(unique(suggested)).map((v) => (
                <option key={v} value={v} />
              ))}
            </datalist>
          )}
        </>
      )}
      <button className="x" aria-label={'移除' + fields[c.field] + '条件'} onClick={remove}>
        <Icon name="x" size={14} />
      </button>
    </div>
  )
}

function Conditions({ tree, update, doc, data, remove, depth = 0 }) {
  const [adding, setAdding] = useState(false)
  function setChild(i, next) {
    const children = tree.children.slice()
    if (next) children[i] = next
    else children.splice(i, 1)
    if (remove && !children.length) return remove()
    update({ ...tree, children })
  }
  function add(child) {
    update({ ...tree, children: [...tree.children, child] })
    setAdding(false)
  }
  const op = (tree.not ? '!' : '') + tree.join
  return (
    <div className={'condition-list' + (depth ? ' nested' : '')}>
      {(tree.children.length > 1 || tree.not || depth > 0) && (
        <div className="logic">
          <Choice
            label="组合方式"
            value={op}
            choices={{ all: '同时满足', any: '满足任一', '!all': '不全部满足', '!any': '都不满足' }}
            onChange={(v) => update({ ...tree, not: v.startsWith('!'), join: v.replace('!', '') })}
          />
          {remove && (
            <button className="x" aria-label="移除条件组" onClick={remove}>
              <Icon name="x" size={14} />
            </button>
          )}
        </div>
      )}
      {tree.children.map((child, i) => {
        const props = { doc, data, update: (v) => setChild(i, v), remove: () => setChild(i, null) }
        return child.children ? (
          <Conditions key={i} tree={child} depth={depth + 1} {...props} />
        ) : (
          <Criterion key={i} criterion={child} {...props} />
        )
      })}
      {!adding ? (
        <button className="text-link" onClick={() => setAdding(true)}>
          <Icon name="plus" size={14} />
          添加条件
        </button>
      ) : (
        <div className="small-picker">
          {Object.entries(fields).map(([key, name]) => (
            <button key={key} onClick={() => add(atom(key))}>
              {name}
            </button>
          ))}
          <button onClick={() => add(branch([atom(), atom()], 'any'))}>条件组</button>
          <button onClick={() => setAdding(false)}>收起</button>
        </div>
      )}
    </div>
  )
}

function CheckNodes({ result, sources, back, backLabel, edit }) {
  const [query, setQuery] = useState('')
  const [why, setWhy] = useState(false)
  const filtered = (n) =>
    [n.name, n.sourceName].some((v) => v.toLowerCase().includes(query.trim().toLowerCase()))
  const shown = result.chosen.filter(filtered)
  const excluded = result.excluded.filter((x) => filtered(x.node))
  return (
    <div className="subview result-view">
      <div className="inner-title">
        <Back label={backLabel} onClick={back} />
        {edit && (
          <button className="text-link" onClick={edit}>
            <Icon name="pencil" size="sm" />
            改选取
          </button>
        )}
      </div>
      <div className="selection-label">本次选中 {result.chosen.length} 个节点</div>
      <div className="preview-content">
        {result.chosen.length + result.excluded.length > 8 && (
          <input
            className="write"
            value={query}
            aria-label="查找节点"
            placeholder="查找节点"
            onChange={(e) => setQuery(e.target.value)}
          />
        )}
        <div className="node-list scroll">
          {shown.map((n) => (
            <div className="node" key={n.key}>
              <span>{n.name}</span>
              <small>{n.sourceName}</small>
            </div>
          ))}
          {!shown.length && <p>{query ? '没有找到' : '这次没有节点符合条件'}</p>}
        </div>
        {excluded.length > 0 && (
          <>
            <button className="explain" aria-expanded={why} onClick={() => setWhy(!why)}>
              <Icon name={why ? 'chevD' : 'chevR'} size={13} />
              已排除 {excluded.length} 个
            </button>
            {why && (
              <div className="node-list scroll">
                {excluded.map(({ node, reason }) => (
                  <div className="node" key={node.key}>
                    <span>{node.name}</span>
                    <small>{phrase(reason, sources)}</small>
                  </div>
                ))}
              </div>
            )}
          </>
        )}
      </div>
    </div>
  )
}

export function SelectNodes({ current, back, doc, data, save, group, inspect, fresh, register }) {
  const [tree, setTree] = useState(() => current?.where || branch(fresh ? [atom()] : []))
  const [checking, setChecking] = useState(inspect)
  const [direct, setDirect] = useState(inspect)
  const dirty = JSON.stringify(tree) !== JSON.stringify(current.where ?? branch(fresh ? [atom()] : []))
  useLayoutEffect(() => {
    register.current = { dirty, back: checking && !direct ? () => setChecking(false) : back }
    return () => {
      register.current = null
    }
  }, [dirty, checking, direct, register, back])
  const valid = !tree.children.length || complete(tree)
  const where = tree.children.length ? tree : null
  const result = valid ? evaluate(data.pool(current.ref), where) : null
  if (checking && result)
    return (
      <CheckNodes
        result={result}
        sources={doc.sources}
        backLabel={direct ? group.name : '选取条件'}
        back={direct ? back : () => setChecking(false)}
        edit={
          direct
            ? () => {
                setChecking(false)
                setDirect(false)
              }
            : null
        }
      />
    )
  return (
    <div
      className="subview"
      onKeyDown={(e) => {
        if (e.key === 'Enter' && !e.nativeEvent.isComposing && e.target.tagName === 'INPUT') e.target.blur()
      }}
    >
      <div className="inner-title">
        {dirty ? (
          <button className="back" onClick={back}>
            取消
          </button>
        ) : (
          <Back label={group.name} onClick={back} />
        )}
        <button
          className="done"
          disabled={!valid}
          onClick={() => save({ ...current, flat: where ? true : current.flat, where })}
        >
          完成
        </button>
      </div>
      <div className="selection-label">
        {current.ref === 'all' ? '选取节点' : '从「' + title(doc, current.ref) + '」选取节点'}
      </div>
      <Conditions tree={tree} update={setTree} doc={doc} data={data} />
      {where && current.ref !== 'all' && !current.flat && (
        <div className="soft">筛选后只加入符合条件的节点。</div>
      )}
      {!valid ? (
        <div className="soft prompt">
          {tree.children.some((c) => c.field === 'port' && !complete(c))
            ? '端口填 0 到 65535 之间的整数'
            : '请填入条件值'}
        </div>
      ) : !data.all.length ? (
        <div className="soft prompt">暂无预览，可先保存选取条件</div>
      ) : (
        <button className="check-head" onClick={() => setChecking(true)}>
          <span aria-live="polite">本次选中 {result.chosen.length} 个节点</span>
          <Icon name="chevR" />
        </button>
      )}
    </div>
  )
}

export function AddMember({ group, back, doc, shelf, data, pick, filter }) {
  const [q, setQ] = useState('')
  const all = [...new Set([...shelf, ...doc.groups.map((g) => g.id)])].filter(
    (id) => canAdd(doc, group.id, id) && title(doc, id).toLowerCase().includes(q.trim().toLowerCase()),
  )
  return (
    <div className="subview">
      <div className="inner-title">
        <Back onClick={back} label={group.name} />
        <span>添加成员</span>
      </div>
      <button className="pick-line filter" onClick={filter}>
        <Icon name="locate" size={16} />
        按条件选取
        <Icon name="chevR" />
      </button>
      {all.length > 10 || q ? (
        <input
          className="write"
          placeholder="查找成员"
          aria-label="查找成员"
          value={q}
          onChange={(e) => setQ(e.target.value)}
        />
      ) : null}
      <div className="pick-list scroll">
        {all.map((id) => (
          <button key={id} className="pick-line" onClick={() => pick(member(id, id === 'all'))}>
            {title(doc, id)}
            <small>
              {byId(doc.groups, id)
                ? '策略组'
                : builtin(id)
                  ? ''
                  : data.all.length
                    ? data.pool(id).length + ' 个'
                    : '未预览'}
            </small>
          </button>
        ))}
        {!all.length && <p>没有可添加的成员</p>}
      </div>
    </div>
  )
}
