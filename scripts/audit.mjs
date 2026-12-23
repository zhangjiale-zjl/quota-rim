import { readFileSync, readdirSync } from 'node:fs'
import { extname, join } from 'node:path'
import ts from 'typescript'
import { parse } from 'svelte/compiler'

const sources = ['src', 'src-tauri', 'tests', 'configs']
const issues = []
const textFormats = new Set(['.rs', '.ts', '.cjs', '.ps1', '.svelte', '.css', '.json', '.toml', '.svg'])
const numberPattern = /(?<![\w.])(?:0[xX][\da-fA-F_]+|0[oO][0-7_]+|\d[\d_]*(?:\.\d+)?)(?!\w)/g
const secretPattern = /sk-(?:admin-)?[a-zA-Z0-9_-]{12,}|-----BEGIN (?:RSA |EC )?PRIVATE KEY-----/
const logging = /\b(?:console\.(?:info|log|warn|debug|error)|(?:dbg|e?print(?:ln)?|trace|info|debug|warn|error)!)\s*\(/
let count = 0

function scanTypescript(path, source) {
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true)
  function visit(node, named = false) {
    const constant = ts.isVariableDeclaration(node) && /^[A-Z][A-Z_0-9]*$/.test(node.name.getText(tree))
      && (node.parent.flags & ts.NodeFlags.Const) !== 0
    if (!named && ts.isNumericLiteral(node) && ![0, 1].includes(Number(node.text))) {
      issues.push(path + ' unnamed number ' + node.text)
    }
    ts.forEachChild(node, child => visit(child, named || constant))
  }
  visit(tree)
}

function scanSvelte(path, source) {
  const ast = parse(source, { modern: true })
  for (const script of [ast.module, ast.instance]) {
    if (script) scanTypescript(path, source.slice(script.content.start, script.content.end))
  }
  function visit(node) {
    if (!node || typeof node !== 'object') return
    if (node.type === 'Literal' && typeof node.value === 'number' && ![0, 1].includes(node.value)) {
      issues.push(path + ' unnamed template number ' + node.value)
    }
    for (const [key, child] of Object.entries(node)) {
      if (key !== 'loc' && key !== 'metadata') visit(child)
    }
  }
  visit(ast.fragment)
}

function scanRust(path, source) {
  const logic = source.replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*|\/\*[\s\S]*?\*\//g, '')
    .replace(/\bconst\s+[A-Z_][A-Z_0-9]*\s*:[^;]+;/g, '')
  for (const [literal] of logic.matchAll(numberPattern)) {
    if (![0, 1].includes(Number(literal.replaceAll('_', '')))) issues.push(path + ' unnamed number ' + literal)
  }
}

for (const root of sources) {
  for (const item of readdirSync(root, { recursive: true, withFileTypes: true })) {
    const ext = extname(item.name)
    if (!item.isFile() || !textFormats.has(ext)) continue
    const path = join(item.parentPath, item.name)
    const source = readFileSync(path, 'utf8')
    count++
    if (/\b(?:try|catch|finally)\b/.test(source)) issues.push(path + ' exception syntax')
    if (secretPattern.test(source)) issues.push(path + ' potential secret')
    if (['.rs', '.ts', '.svelte'].includes(ext) && logging.test(source)) issues.push(path + ' logging sink')
    if (ext === '.rs') scanRust(path, source)
    if (ext === '.ts' || ext === '.cjs') scanTypescript(path, source)
    if (ext === '.svelte') scanSvelte(path, source)
    if (root === 'configs' && /^\s*\w*(?:token|key|password|secret)\w*\s*=/im.test(source)) {
      issues.push(path + ' secret field')
    }
  }
}

console.log('Audit', count, 'files,', issues.length, 'findings')
if (issues.length) {
  console.error(issues.join('\n'))
  process.exitCode = 1
}
