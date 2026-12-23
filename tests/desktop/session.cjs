const assert = require('node:assert/strict')
const { spawn } = require('node:child_process')
const fs = require('node:fs')
const http = require('node:http')
const path = require('node:path')
const os = require('node:os')
const { setTimeout: delay } = require('node:timers/promises')
const { chromium } = require('playwright-core')

const LOOPBACK = '127.0.0.1'
const START_TIMEOUT = 20000
const ACTION_TIMEOUT = 5000
const RETRY_MS = 80
const STALE_PROFILE_RETRIES = 8
const RETRY_DELAY = 250
const BAD_REQUEST = 400
const TEMP_PREFIX = 'quota-rim-e2e-'
const gpt = require('../fixtures/gpt.json')
const wallet = require('../fixtures/deepseek.json')
const costs = require('../fixtures/openai.json')

async function until(check, description, timeout = ACTION_TIMEOUT) {
  const end = Date.now() + timeout
  do {
    const value = await check()
    if (value) return value
    await delay(RETRY_MS)
  } while (Date.now() < end)
  assert.fail('Timed out waiting for ' + description)
}

function respond(request, response, session) {
  const route = new URL(request.url, 'http://' + LOOPBACK).pathname
  const expected = {
    '/usage': 'fixture-login', '/balance': session.walletAuth ?? 'fixture-wallet', '/costs': 'fixture-environment',
  }
  const authorized = Object.hasOwn(expected, route) &&
    request.headers.authorization === 'Bearer ' + expected[route]
  const call = { route, authorized }
  session.calls.push(call)
  response.setHeader('content-type', 'application/json')
  if (!authorized) {
    response.writeHead(BAD_REQUEST)
    return response.end('{}')
  }
  if (session.stalledRoute === route) {
    response.once('close', () => { call.cancelled = !response.writableEnded })
    return
  }
  const body = {
    '/usage': session.gptUsage ?? gpt, '/balance': wallet,
    '/costs': costs,
  }[route]
  if (route === '/costs') {
    const MS_PER_SECOND = 1000
    const day = new Date()
    day.setUTCHours(0, 0, 0, 0)
    return response.end(JSON.stringify({ has_more: false, data: [
      { ...body.data[0], start_time: day.getTime() / MS_PER_SECOND },
    ] }))
  }
  response.end(JSON.stringify(body))
}

class Session {
  constructor(executable, output) {
    this.executable = executable
    this.output = output
    this.calls = []
    this.errors = []
    this.runs = 0
    this.temp = fs.realpathSync(os.tmpdir())
    this.root = fs.mkdtempSync(path.join(this.temp, TEMP_PREFIX))
    this.settings = path.join(this.root, 'preferences')
    this.config = path.join(this.settings, 'config.toml')
    this.stopFile = path.join(this.settings, 'stop')
    fs.mkdirSync(this.settings)
    fs.writeFileSync(path.join(this.root, 'login.json'), JSON.stringify({
      access_token: 'fixture-login', account_id: 'fixture-account',
    }))
    this.cli = path.join(this.root, 'agy.cmd')
    fs.copyFileSync(path.join(__dirname, '../fixtures/agy.cmd'), this.cli)
    fs.copyFileSync(path.join(__dirname, '../fixtures/agy.json'), path.join(this.root, 'agy.json'))
    this.server = http.createServer((req, res) => respond(req, res, this))
  }

  async start() {
    if (!this.server.listening) {
      await new Promise((resolve, reject) => this.server.once('error', reject).listen(0, LOOPBACK, resolve))
    }
    const profile = path.join(this.root, 'webview-' + ++this.runs)
    fs.mkdirSync(profile)
    if (fs.existsSync(this.stopFile)) fs.unlinkSync(this.stopFile)
    const env = {
      ...process.env, QUOTARIM_E2E_ROOT: this.root,
      CODEX_HOME: path.join(this.root, 'local-codex'),
      QUOTARIM_E2E_HTTP: String(this.server.address().port),
      WEBVIEW2_USER_DATA_FOLDER: profile,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0 --disable-background-networking',
    }
    const child = spawn('powershell.exe', [
      '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'RemoteSigned', '-File',
      path.resolve(__dirname, '../background-desktop.ps1'), '-Executable', this.executable,
    ], { env, windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] })
    let diagnostic = ''
    child.stdout.on('data', data => { diagnostic += data })
    child.stderr.on('data', data => { diagnostic += data })
    this.exited = new Promise(resolve => {
      child.once('error', error => resolve({ error: error.message }))
      child.once('close', code => resolve({ code, diagnostic }))
    })
    // Use only the ephemeral port written by this instance's private WebView2 profile.
    const portFile = path.join(profile, 'EBWebView', 'DevToolsActivePort')
    let exited
    this.exited.then(result => { exited = result })
    const endpoint = await until(() => {
      if (exited) assert.fail('Host exited before WebView2 startup ' + JSON.stringify(exited))
      if (!fs.existsSync(portFile)) return false
      const [port, browser] = fs.readFileSync(portFile, 'utf8').trim().split(/\r?\n/)
      if (!/^\d+$/.test(port) || !browser?.startsWith('/devtools/browser/')) return false
      return 'ws://' + LOOPBACK + ':' + port + browser
    }, 'private WebView2 endpoint', START_TIMEOUT)
    this.browser = await chromium.connectOverCDP(endpoint, { timeout: START_TIMEOUT })
    this.context = this.browser.contexts()[0]
    this.context.setDefaultTimeout(ACTION_TIMEOUT)
    const observe = page => page.on('pageerror', error => this.errors.push(error.message))
    this.context.pages().forEach(observe)
    this.context.on('page', observe)
    this.main = await this.page(false)
    await this.main.locator('.qr-rail').waitFor()
  }

  async page(settings) {
    return until(() => this.context.pages().find(page =>
      page.url().includes('tauri.localhost') && page.url().includes('view=settings') === settings
    ), settings ? 'control center' : 'HUD')
  }

  async stop() {
    if (!this.exited) return
    fs.writeFileSync(this.stopFile, '')
    const result = await this.exited
    this.exited = undefined
    if (this.browser?.isConnected()) await this.browser.close()
    assert.equal(result.code, 0, result.error || result.diagnostic)
    assert.match(result.diagnostic, /1 passed/)
    assert.deepEqual(this.errors, [])
  }

  async restart() {
    await this.stop()
    await this.start()
  }

  async capture() {
    fs.mkdirSync(this.output, { recursive: true })
    for (const page of this.context?.pages() || []) {
      const name = page === this.main ? 'main' : 'settings'
      await page.screenshot({ path: path.join(this.output, name + '.png'), timeout: ACTION_TIMEOUT })
        .then(() => {}, () => {})
    }
  }

  async dispose() {
    const stopped = await this.stop().then(() => null, error => error)
    this.server.closeAllConnections()
    this.server.close()
    const folder = fs.realpathSync(this.root)
    assert.equal(folder, this.root)
    assert.equal(path.dirname(folder), this.temp)
    assert.ok(path.basename(folder).startsWith(TEMP_PREFIX))
    await fs.promises.rm(folder, { recursive: true, force: true,
      maxRetries: STALE_PROFILE_RETRIES, retryDelay: RETRY_DELAY })
    if (stopped) throw stopped
  }
}

module.exports = { Session, until }
