import { useState, useRef } from 'react'
import { Button, Icon } from './ui.js'
import { clients } from './desk.js'
import { importNodes, sampleSource, localLink } from './transfer.js'

export function Subscriptions({ doc, commit, fileRef, error, setError, addNodes, uid }) {
  const [value, setValue] = useState('')
  function add(e) {
    e.preventDefault()
    const text = value.trim()
    if (!text) return
    const s = sampleSource(text, doc)
    if (s) {
      const id = uid()
      commit((d) => d.sources.push({ ...s, id }))
    } else {
      const nodes = importNodes(text)
      if (!nodes.length) return setError('请粘贴订阅链接或节点地址')
      addNodes('我的节点', nodes)
    }
    setValue('')
    setError('')
  }
  return (
    <div className="pop" role="dialog" aria-label="订阅">
      {doc.sources.length > 0 && (
        <div className="source-list scroll">
          {doc.sources.map((s) => (
            <div className="ln" key={s.id}>
              <span title={s.name}>{s.name}</span>
              <small>{s.nodes.length} 个节点</small>
              <button
                className="x"
                aria-label={'移除 ' + s.name}
                onClick={() =>
                  commit((d) => {
                    d.sources = d.sources.filter((o) => o.id !== s.id)
                  })
                }
              >
                <Icon name="x" size="sm" />
              </button>
            </div>
          ))}
        </div>
      )}
      <form onSubmit={add}>
        <input
          className="write"
          value={value}
          onChange={(e) => {
            setValue(e.target.value)
            setError('')
          }}
          aria-label="订阅链接或节点"
          placeholder="订阅链接，或者节点"
          autoCapitalize="off"
          autoComplete="off"
          spellCheck="false"
        />
        {value.trim() && (
          <button className="send" aria-label="添加订阅">
            <Icon name="plus" />
          </button>
        )}
      </form>
      {error && (
        <div className="err" role="status">
          {error}
        </div>
      )}
      <button className="chip" onClick={() => fileRef.current.click()}>
        <Icon name="file" size="sm" />
        本地文件
      </button>
      <div className="fine-print">链接只载入示例节点，本地文件只在此页读取。</div>
    </div>
  )
}

export function Export({ doc, client, setClient, loose, data }) {
  const [copied, copy] = useState(false)
  const [fallback, setFallback] = useState('')
  const message = useRef(null)
  const waiting = loose.length
  const incomplete = doc.rules.filter((r) => r.to && !r.fill.length).map((r) => r.name)
  const empty = doc.groups.filter((g) => !g.members.length).map((g) => g.name)
  const reminders = [
    waiting > 0 && waiting + ' 张草稿还没接好',
    incomplete.length > 0 && incomplete.join('、') + ' 还没有规则',
    empty.length > 0 && empty.join('、') + ' 还没有成员',
    !data.all.length && '当前没有节点预览',
  ].filter(Boolean)
  async function copyLink() {
    const link = localLink(window.location.href, doc, client)
    try {
      await navigator.clipboard.writeText(link)
      copy(true)
      clearTimeout(message.current)
      message.current = setTimeout(() => copy(false), 2000)
    } catch {
      setFallback(link)
    }
  }
  return (
    <div className="pop export" role="dialog" aria-label="导出">
      <div className="chips">
        {clients.map((c) => (
          <button
            className={'chip ' + (client === c ? 'on' : '')}
            key={c}
            aria-pressed={client === c}
            onClick={() => {
              setClient(c)
              copy(false)
              setFallback('')
            }}
          >
            {c}
          </button>
        ))}
      </div>
      {!!reminders.length && (
        <div className="fine-print" role="status">
          {reminders.join('。')}
        </div>
      )}
      <Button icon={copied ? 'check' : 'copy'} tone="violet" onClick={copyLink}>
        {copied ? '已复制' : '复制试用链接'}
      </Button>
      {fallback && (
        <input
          aria-label="手动复制链接"
          className="write"
          readOnly
          value={fallback}
          onFocus={(e) => e.target.select()}
        />
      )}
      <div className="fine-print">本机试用链接，含方案内容。请勿填入密钥。</div>
    </div>
  )
}
