import { expect, it } from 'vitest'
import { ALL_SOURCES } from '../../../src/common/constants'
import type { Config } from '../../../src/common/types'
import { emptyKeyDrafts, hasChanges, keyChanges, mergeDraft, proxyHost, toggleProvider, validEnvVar } from '../../../src/ui/stores/settings'

it('按内容比较嵌套凭据，保留各服务的独立草稿并接收外部更新', () => {
  const base: Pick<Config, 'apiAuth' | 'monitor'> = {
    monitor: null,
    apiAuth: { deepseek: { source: 'env', envVar: 'DEEPSEEK_API_KEY' } },
  }
  const draft = structuredClone(base)
  const current = structuredClone(base)
  current.monitor = 'other'
  current.apiAuth.openai_api = { source: 'env', envVar: 'OPENAI_ADMIN_KEY' }
  expect(hasChanges(base, draft)).toBe(false)
  expect(mergeDraft(base, draft, current)).toEqual(current)
  draft.apiAuth.deepseek!.envVar = 'MY_VAR'
  expect(hasChanges(base, draft)).toBe(true)
  const merged = mergeDraft(base, draft, current)
  expect(merged.monitor).toBe(current.monitor)
  expect(merged.apiAuth.openai_api).toEqual(current.apiAuth.openai_api)
  expect(merged.apiAuth.deepseek).toEqual(draft.apiAuth.deepseek)
  draft.apiAuth.deepseek!.envVar = 'DEEPSEEK_API_KEY'
  expect(hasChanges(base, draft)).toBe(false)
  draft.apiAuth.deepseek!.source = 'vault'
  expect(hasChanges(base, draft)).toBe(true)
  delete draft.apiAuth.deepseek
  expect(hasChanges(base, draft)).toBe(true)
  expect(mergeDraft(base, draft, current).apiAuth).toEqual({ openai_api: current.apiAuth.openai_api })
})

it('环境变量名遵守长度、首字符和 ASCII 限制', () => {
  const MAX_NAME = 128
  for (const name of ['_', '_Test1', 'OPENAI_ADMIN_KEY', 'a'.repeat(MAX_NAME)]) expect(validEnvVar(name)).toBe(true)
  for (const name of [null, '', ' ', 'sk-1234', 'a b', '9VAR', '变量', 'x'.repeat(MAX_NAME + 1)]) {
    expect(validEnvVar(name)).toBe(false)
  }
})

it('环境变量模式隔离凭据管理器的输入和移除操作', () => {
  const edits = emptyKeyDrafts()
  edits.deepseekKey.value = 'fixture'
  edits.openaiKey.remove = true
  const apiAuth: Config['apiAuth'] = { deepseek: { source: 'env', envVar: 'CUSTOM' } }
  expect(keyChanges(edits, apiAuth)).toEqual({ deepseekKey: null, openaiKey: '' })
  apiAuth.openai_api = { source: 'env', envVar: 'ADMIN' }
  expect(keyChanges(edits, apiAuth)).toEqual({ deepseekKey: null, openaiKey: null })
})

it('设置窗保留手动编辑，同时接收拖拽位置和托盘数据源变更', () => {
  const base = { monitor: 'A', side: 'left', enabled: ['gpt'], language: 'auto' }
  const draft = { ...base, language: 'en-US', enabled: [...base.enabled] }
  const current = { ...base, monitor: 'B', side: 'right', enabled: ['openai_api', 'gpt'] }
  expect(mergeDraft(base, draft, current)).toEqual({ ...current, language: 'en-US' })
  expect(draft.monitor).toBe('A')
})

it('面板拖动高度同步到设置草稿，并保留其他未保存修改', () => {
  const CUSTOM = 724
  const base = { fullPanelHeight: null as number | null, displayMode: 'full' }
  const draft = { ...base, displayMode: 'minimal' }
  const resized = { ...base, fullPanelHeight: CUSTOM }
  const merged = mergeDraft(base, draft, resized)
  expect(merged).toEqual({ ...draft, fullPanelHeight: CUSTOM })
  expect(mergeDraft(resized, merged, base)).toEqual(draft)
})

it('设置窗保留未保存的排序', () => {
  const base = { order: ['openai_api', 'gpt'], locked: false }
  const draft = { order: ['gpt', 'openai_api'], locked: false }
  expect(mergeDraft(base, draft, { ...base, locked: true })).toEqual({ ...draft, locked: true })
})

it('启用开关按当前顺序恢复，撤销更改后不再标记为未保存', () => {
  const order = [...ALL_SOURCES].reverse()
  const hidden = toggleProvider(order, order, 'openai_api')
  expect(hidden).not.toContain('openai_api')
  expect(hasChanges({ enabled: order }, { enabled: hidden })).toBe(true)
  expect(hasChanges({ enabled: order }, { enabled: toggleProvider(order, hidden, 'openai_api') })).toBe(false)
})

it('未编辑的密钥保持原值，移除可撤销且不覆盖其他密钥草稿', () => {
  const drafts = emptyKeyDrafts()
  expect(keyChanges(drafts)).toEqual({ deepseekKey: null, openaiKey: null })
  drafts.deepseekKey.value = '  sample  '
  drafts.openaiKey.value = '  other  '
  drafts.deepseekKey.remove = true
  expect(keyChanges(drafts)).toEqual({ deepseekKey: '', openaiKey: 'other' })
  drafts.deepseekKey.remove = false
  expect(keyChanges(drafts)).toEqual({ deepseekKey: 'sample', openaiKey: 'other' })
})

it('网络摘要仅显示有效代理的主机与端口', () => {
  expect(proxyHost('https://proxy.example:8080/')).toBe('proxy.example:8080')
  for (const value of [null, 'abc', 'ftp://host', 'http://user@host', 'https://host/path', 'https://host/?q=1', 'https://host#']) {
    expect(proxyHost(value)).toBeNull()
  }
})
