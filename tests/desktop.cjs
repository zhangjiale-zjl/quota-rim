// Run with Node on Windows. Each case gets its own desktop, profile and HTTP service.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const { parseArgs } = require('node:util')
const { spawnSync } = require('node:child_process')
const { test } = require('node:test')
const { Session } = require('./desktop/session.cjs')
const cases = require('./desktop/cases.cjs')

const ROOT = path.resolve(__dirname, '..')
const OUTPUT = path.join(ROOT, 'output', 'e2e')
const MANIFEST = path.join(OUTPUT, 'host.json')
const MAX_BUILD_OUTPUT = 32 * 1024 * 1024
const NAME_WIDTH = 16
const JSON_INDENT = 2
const CASE_TIMEOUT = 90000
const { values } = parseArgs({
  options: {
    case: { type: 'string', multiple: true },
    list: { type: 'boolean' },
    'no-build': { type: 'boolean' },
    'skip-frontend': { type: 'boolean' },
  },
})
const names = [...new Set(values.case || Object.keys(cases))]
if (values.list) {
  for (const [name, item] of Object.entries(cases)) console.log(name.padEnd(NAME_WIDTH), item.description)
  process.exit(0)
}
for (const name of names) assert.ok(Object.hasOwn(cases, name), 'Unknown case ' + name + '. See --list')
assert.equal(process.platform, 'win32', 'The desktop suite needs Windows and WebView2')

function build() {
  const env = { ...process.env, CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS || '1' }
  const options = { cwd: ROOT, env, windowsHide: true, encoding: 'utf8', maxBuffer: MAX_BUILD_OUTPUT }
  if (!values['skip-frontend']) {
    const vite = spawnSync(process.execPath, ['node_modules/vite/bin/vite.js', 'build'],
      { ...options, stdio: 'inherit' })
    assert.equal(vite.status, 0, 'Frontend build failed')
  }
  const cargo = spawnSync('cargo', ['test', '--locked', '-p', 'quota-rim', '--lib',
    '--no-run', '--message-format=json-render-diagnostics'], { ...options, stdio: ['ignore', 'pipe', 'inherit'] })
  assert.equal(cargo.status, 0, 'Rust desktop test build failed')
  const host = cargo.stdout.trim().split(/\r?\n/).map(line => JSON.parse(line)).find(message =>
    message.reason === 'compiler-artifact' && message.target.name === 'quota_rim' && message.executable)
  assert.ok(host, 'No desktop test host in Cargo artifacts')
  fs.mkdirSync(OUTPUT, { recursive: true })
  fs.writeFileSync(MANIFEST, JSON.stringify({ file: path.basename(host.executable) }))
  return host.executable
}

const deps = path.join(ROOT, 'target', 'debug', 'deps')
const executable = values['no-build']
  ? path.join(deps, JSON.parse(fs.readFileSync(MANIFEST, 'utf8')).file)
  : build()
assert.equal(path.dirname(fs.realpathSync(executable)), fs.realpathSync(deps))
assert.match(path.basename(executable), /^quota_rim-[\da-f]+\.exe$/i)
const run = path.join(OUTPUT, new Date().toISOString().replace(/[:.]/g, '-') + '-' + process.pid)
fs.mkdirSync(run, { recursive: true })
console.log('Report directory', run)

for (const name of names) {
  const item = cases[name]
  test(name + ' — ' + item.description, { timeout: CASE_TIMEOUT }, async t => {
    const session = new Session(executable, path.join(run, name))
    const started = Date.now()
    const result = { name, description: item.description, metrics: {} }
    t.after(async () => {
      const cleanup = await session.dispose().then(() => null, error => error)
      result.elapsedMs = Date.now() - started
      result.launches = session.runs
      result.requests = session.calls
      result.pageErrors = session.errors
      result.ok = Boolean(result.complete && !cleanup)
      if (cleanup) result.cleanup = cleanup.message
      fs.writeFileSync(path.join(run, name + '.json'), JSON.stringify(result, null, JSON_INDENT))
      if (cleanup) throw cleanup
    })
    const execute = async () => {
      item.prepare?.(session)
      await session.start()
      await item.run(session, result.metrics)
      assert.ok(session.calls.every(call => call.authorized), 'Unexpected request or credential')
    }
    await execute().then(() => {
      result.complete = true
      if (Object.keys(result.metrics).length) t.diagnostic(JSON.stringify(result.metrics))
    }, async error => {
      result.failure = error.message
      await session.capture()
      throw error
    })
  })
}
