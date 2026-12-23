// Protocol fixture. Nothing in this process reads a browser profile or a real login.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const readline = require('node:readline')
const root = process.env.QUOTARIM_E2E_ROOT
const home = process.env.CODEX_HOME
const managed = home === path.join(root, 'preferences', 'codex')
const loginId = 'test-login'
const file = name => path.join(root, name)
const flag = name => fs.existsSync(file(name))
const send = data => process.stdout.write(JSON.stringify(data) + '\n')
const event = (method, params) => send({ method, params })
const POLL_MS = 20
const SESSION_USAGE = 31
const LOCAL_USAGE = 13
const WEEKLY_USAGE = 62
const SHORT_MINUTES = 300
const WEEK_MINUTES = 10080
const RESET = 1900000000

assert.ok(managed || home === file('local-codex'))
assert.equal(process.env.OPENAI_API_KEY, undefined)
let initialized = false
readline.createInterface({ input: process.stdin }).on('line', line => {
  const { id, method, params } = JSON.parse(line)
  const reply = result => send({ id, result })
  fs.appendFileSync(file('calls.log'), (managed ? 'separate ' : 'local ') + method + '\n')
  if (method === 'initialize') {
    assert.ok(params.clientInfo.name)
    return reply({ userAgent: 'fixture' })
  }
  if (method === 'initialized') {
    initialized = true
    return
  }
  assert.ok(initialized)
  if (method === 'account/login/start') {
    assert.equal(params.type, 'chatgpt')
    assert.ok(managed)
    const authUrl = flag('untrusted') ? 'https://auth.openai.com.invalid/authorize' : 'https://auth.openai.com/quotarim-fixture'
    reply({ type: 'chatgpt', loginId, authUrl })
    const pending = setInterval(() => {
      if (!flag('browser-requested') || flag('hold')) return
      clearInterval(pending)
      event('account/login/completed', { loginId: 'another-session', success: false })
      if (flag('reject')) {
        event('account/login/completed', { loginId, success: false, error: 'sensitive-fixture' })
        return
      }
      fs.writeFileSync(path.join(home, 'authorized'), 'fixture')
      event('account/login/completed', { loginId, success: true })
    }, POLL_MS)
    return
  }
  if (method === 'account/read') {
    const authenticated = managed ? fs.existsSync(path.join(home, 'authorized')) : !flag('signed-out')
    const email = managed ? 'separate@example.org' : 'local@example.org'
    return reply({ account: authenticated ? { type: 'chatgpt', planType: 'plus', email } : null })
  }
  assert.equal(method, 'account/rateLimits/read')
  const codex = {
    planType: 'plus',
    primary: { usedPercent: managed ? SESSION_USAGE : LOCAL_USAGE, windowDurationMins: SHORT_MINUTES, resetsAt: RESET },
    secondary: { usedPercent: WEEKLY_USAGE, windowDurationMins: WEEK_MINUTES, resetsAt: RESET },
    credits: { balance: '6.75' },
  }
  reply({ rateLimitsByLimitId: { codex }, rateLimits: {} })
})
