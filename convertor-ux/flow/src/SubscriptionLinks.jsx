import { useState } from 'react'
import { ChevronDown, Plus, X } from 'lucide-react'
import { Select } from './controls.jsx'
import { clients, uid } from './model.js'
import { changeClient } from './subscription.js'

function LinkParameters({ row, update }) {
  const { client, ua = '', query = [], auth = {} } = row
  const changeQuery = (i, patch) =>
    update({
      query: query.map((item, index) => (index === i ? { ...item, ...patch } : item)),
    })
  return (
    <div className="link-parameters block">
      <label className="field">
        User-Agent
        <input
          className="input"
          placeholder="跟随客户端"
          autoComplete="off"
          spellCheck={false}
          aria-label={client + ' User-Agent'}
          value={ua}
          onChange={(e) => update({ ua: e.target.value })}
        />
      </label>
      <div className="block">
        <div className="caption">
          Query 参数
          <button className="subtle" onClick={() => update({ query: [...query, { k: '', v: '' }] })}>
            <Plus size={15} />
            添加参数
          </button>
        </div>
        {query.map(({ k, v }, i) => (
          <div className="query-pair" key={i}>
            <input
              className="input"
              aria-label={client + ' 参数名 ' + (i + 1)}
              placeholder="参数名"
              value={k}
              autoComplete="off"
              spellCheck={false}
              onChange={(e) => changeQuery(i, { k: e.target.value })}
            />
            <span>=</span>
            <input
              className="input"
              aria-label={client + ' 参数值 ' + (i + 1)}
              placeholder="参数值"
              value={v}
              autoComplete="off"
              spellCheck={false}
              onChange={(e) => changeQuery(i, { v: e.target.value })}
            />
            <button
              className="icon compact"
              aria-label={'删除参数 ' + (i + 1)}
              onClick={() => update({ query: query.filter((_, index) => index !== i) })}
            >
              <X />
            </button>
          </div>
        ))}
      </div>
      <div className="block">
        <div className="caption">Basic Auth</div>
        <div className="auth-pair">
          <input
            className="input"
            aria-label={client + ' 用户名'}
            placeholder="用户名"
            autoComplete="off"
            spellCheck={false}
            value={auth.user ?? ''}
            onChange={(e) => update({ auth: { ...auth, user: e.target.value } })}
          />
          <input
            className="input"
            aria-label={client + ' 密码'}
            placeholder="密码"
            type="password"
            autoComplete="new-password"
            value={auth.pass ?? ''}
            onChange={(e) => update({ auth: { ...auth, pass: e.target.value } })}
          />
        </div>
      </div>
    </div>
  )
}

function LinkRow({ row, update, select, remove }) {
  const [expanded, toggle] = useState(false)
  const { client, url } = row
  const params = row.query?.filter(({ k }) => k.trim()).length
  const summary = [row.ua?.trim() && 'UA', params && 'Query ' + params, row.auth?.user?.trim() && 'Auth']
    .filter(Boolean)
    .join(' · ')
  return (
    <div className="client-link">
      <div className="link-line">
        <Select label={client + ' 链接的客户端'} value={client} options={clients} onChange={select} />
        <input
          className="input link-url"
          aria-label={client + ' 订阅地址'}
          value={url}
          placeholder="https://"
          autoComplete="off"
          inputMode="url"
          autoCapitalize="off"
          spellCheck={false}
          onChange={(e) => update({ url: e.target.value })}
        />
        <button
          className={'link-toggle' + (summary ? ' configured' : '')}
          aria-label={client + ' 链接参数'}
          aria-expanded={expanded}
          title={summary || 'User-Agent、Query、Basic Auth'}
          onClick={() => toggle(!expanded)}
        >
          {summary && !expanded ? summary : '参数'}
          <ChevronDown size={14} />
        </button>
        {remove && (
          <button className="icon compact" aria-label={'删除 ' + client + ' 链接'} onClick={remove}>
            <X />
          </button>
        )}
      </div>
      {expanded && <LinkParameters row={row} update={update} />}
    </div>
  )
}

export function SubscriptionLinks({ rows, change }) {
  const free = clients.find((client) => !rows.some((row) => row.client === client))
  return (
    <section className="block subscription-links">
      <div className="caption">
        客户端链接
        {free && (
          <button
            className="subtle"
            onClick={() => change([...rows, { key: uid(), client: free, url: '' }])}
          >
            <Plus size={15} />
            添加链接
          </button>
        )}
      </div>
      {rows.map((row, i) => (
        <LinkRow
          key={row.key}
          row={row}
          select={(client) => change(changeClient(rows, i, client))}
          update={(patch) => change(rows.map((item) => (item === row ? { ...row, ...patch } : item)))}
          remove={rows.length > 1 ? () => change(rows.filter((item) => item !== row)) : null}
        />
      ))}
    </section>
  )
}
