import { describe, expect, it } from 'vitest'
import {
  ALL_SOURCES,
  NAMES,
  ORDER_ALPHA,
  ORDER_APIS_FIRST,
  ORDER_SUBS_FIRST,
  SHORT_NAMES,
} from '../../../src/common/constants'
import { filterProviders, orderedProviders, PROVIDER_CATALOG } from '../../../src/common/provider_catalog'
import type { Source } from '../../../src/common/types'

const EXPECTED_SOURCES: readonly Source[] = ['gpt', 'agy', 'deepseek', 'openai_api']
const LARGE_CATALOG_SIZE = 36

describe('服务目录', () => {
  it('快捷菜单按偏好排序并保留所有服务，缺失项沿用目录顺序', () => {
    const order = ['openai_api', 'agy'] as const
    expect(orderedProviders(order).map(item => item.id))
      .toEqual(['openai_api', 'agy', 'gpt', 'deepseek'])
    expect(orderedProviders([])).toEqual(PROVIDER_CATALOG)
    expect(orderedProviders(ORDER_ALPHA).map(item => item.id)).toEqual(ORDER_ALPHA)
  })

  it('Antigravity 在完整和紧凑布局中均显示全称，保留 CLI 路径配置', () => {
    expect(PROVIDER_CATALOG.find(item => item.id === 'agy')).toMatchObject({
      displayName: 'Antigravity',
      shortName: 'Antigravity',
      pathField: 'agyPath',
      defaultPathHint: 'agy.exe / agy.cmd',
    })
    expect(NAMES.agy).toBe('Antigravity')
    expect(SHORT_NAMES.agy).toBe('Antigravity')
  })

  it('API 服务声明可编辑的默认环境变量名', () => {
    const api = PROVIDER_CATALOG.filter(item => item.kind === 'apiCredit')
    expect(Object.fromEntries(api.map(item => [item.id, item.defaultEnvVar]))).toEqual({
      deepseek: 'DEEPSEEK_API_KEY',
      openai_api: 'OPENAI_ADMIN_KEY',
    })
  })

  it('每个后端数据源有唯一描述，所有排序预设包含完整目录', () => {
    const ids = PROVIDER_CATALOG.map(item => item.id)
    expect(ids).toEqual(ALL_SOURCES)
    expect(ids).toEqual(EXPECTED_SOURCES)
    expect(new Set(ids).size).toBe(ids.length)
    for (const order of [ORDER_ALPHA, ORDER_APIS_FIRST, ORDER_SUBS_FIRST]) {
      expect([...order].sort()).toEqual([...ids].sort())
    }
    for (const item of PROVIDER_CATALOG) {
      expect(item.monogram).toBeTruthy()
      expect(item.accent).toMatch(/^#[\da-f]{6}$/i)
      if (item.kind === 'subscription') {
        expect(item.defaultPathHint).toBeTruthy()
        expect(item.supportsDiagnostic).toBe(item.authMode === 'cli-cmd')
      } else {
        expect(item.currencySymbol).toBeTruthy()
        expect(item.keyField).toBeTruthy()
      }
    }
  })

  it('按种类筛选，空查询保留原始顺序', () => {
    expect(filterProviders(PROVIDER_CATALOG, 'all', '  ')).toEqual(PROVIDER_CATALOG)
    expect(filterProviders(PROVIDER_CATALOG, 'subscription', '').map(item => item.id))
      .toEqual(['gpt', 'agy'])
    expect(filterProviders(PROVIDER_CATALOG, 'api', '').map(item => item.id))
      .toEqual(['deepseek', 'openai_api'])
  })

  it('同时匹配分类与名称、简称或标识，忽略大小写与首尾空格', () => {
    expect(filterProviders(PROVIDER_CATALOG, 'subscription', ' AntiGRAVITY ').map(item => item.id))
      .toEqual(['agy'])
    expect(filterProviders(PROVIDER_CATALOG, 'api', 'OPENAI_API').map(item => item.id))
      .toEqual(['openai_api'])
    expect(filterProviders(PROVIDER_CATALOG, 'api', 'codex')).toEqual([])
    expect(filterProviders(PROVIDER_CATALOG, 'all', 'unknown')).toEqual([])
    const alias = { ...PROVIDER_CATALOG[0], shortName: 'Unique alias' }
    expect(filterProviders([alias], 'all', 'alias')).toEqual([alias])
  })

  it('大目录仅返回匹配的描述项并保留输入', () => {
    const items = Array.from({ length: LARGE_CATALOG_SIZE }, (_, index) => ({
      ...PROVIDER_CATALOG[0], id: `provider_${index}`, kind: 'apiCredit' as const,
    }))
    const last = items[items.length - 1]
    expect(filterProviders(items, 'api', last.id)).toEqual([last])
    expect(items).toHaveLength(LARGE_CATALOG_SIZE)
    expect(filterProviders(items, 'subscription', '')).toEqual([])
  })
})
