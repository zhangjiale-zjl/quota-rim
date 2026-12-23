import { execFileSync } from 'node:child_process'
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { build } from 'vite'

const target = 'x86_64-pc-windows-msvc'
const output = 'output/release'
const read = path => readFileSync(path, 'utf8').replaceAll('\r\n', '\n').trim()
const crateInfo = JSON.parse(execFileSync('cargo', [
  'metadata', '--format-version', '1', '--locked', '--filter-platform', target,
], { encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 }))
const crates = crateInfo.packages.filter(pkg => pkg.source)
const crateDirs = new Map(crates.map(pkg => [pkg.name, dirname(pkg.manifest_path)]))
const licenses = new Map()
const entries = []

function licenseFiles(directory) {
  return readdirSync(directory, { withFileTypes: true })
    .filter(item => item.isFile() && /^(licen[sc]e|copyright|notice|copying|unlicense)([._ -]|$)/i.test(item.name))
    .map(item => join(directory, item.name)).sort()
}

// Some published crates carry their license at the parent workspace level.
function crateLicenses(pkg) {
  const files = licenseFiles(dirname(pkg.manifest_path))
  if (files.length) return files
  if (/^webview2-com($|-)/.test(pkg.name)) return ['licenses/webview2-rs.txt']
  const shared = {
    'alloc-stdlib': 'alloc-no-stdlib',
    'clipboard-win': 'error-code',
    selectors: 'cssparser',
    'tauri-plugin': 'tauri',
  }[pkg.name]
  return shared ? licenseFiles(crateDirs.get(shared)) : []
}

function record(pkg, url, files) {
  if (!files.length) throw new Error('Missing license for ' + pkg.name)
  const refs = files.map(file => {
    const body = read(file)
    if (!body) throw new Error('Empty license for ' + pkg.name)
    if (!licenses.has(body)) licenses.set(body, licenses.size + 1)
    return '[' + licenses.get(body) + ']'
  })
  entries.push(`${pkg.name} ${pkg.version}  (${pkg.license})  ${refs.join(' ')}\n${url}`)
}

for (const pkg of crates) {
  record(pkg, `https://crates.io/crates/${pkg.name}/${pkg.version}`, crateLicenses(pkg))
}

// Inspect the rendered JS to exclude tools and compiler-only imports.
const result = await build({ build: { write: false }, logLevel: 'error' })
const modules = new Set(['node_modules/tailwindcss'])
for (const chunk of [result].flat().flatMap(bundle => bundle.output)) {
  for (const [id, info] of Object.entries(chunk.modules ?? {})) {
    const folder = id.replaceAll('\\', '/').match(/\/node_modules\/((?:@[^/]+\/)?[^/]+)\//)
    if (folder && info.renderedLength > 0) modules.add('node_modules/' + folder[1])
  }
}
for (const dir of [...modules].sort()) {
  const pkg = JSON.parse(read(join(dir, 'package.json')))
  record(pkg, `https://www.npmjs.com/package/${pkg.name}/v/${pkg.version}`, licenseFiles(dir))
}

const sections = [
  'QuotaRim - third-party software notices',
  'This list covers Rust dependencies for Windows (including build tools) and bundled frontend libraries.\n' +
  'Source packages are available at the links below. Numbers refer to the license texts that follow.',
  ...entries,
  ...Array.from(licenses, ([body, index]) => `========== [${index}] ==========\n\n${body}`),
]
mkdirSync(output, { recursive: true })
writeFileSync(join(output, 'THIRD-PARTY-NOTICES.txt'), sections.join('\n\n') + '\n')
