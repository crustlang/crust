// A small editor without a screen: starts crustd, talks to it, and remembers what it says.
import { spawn } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'

export const sleep = ms => new Promise(done => setTimeout(done, ms))

export class Client {
    constructor(server, { cwd, env = {}, encodings } = {}) {
        this.child = spawn(server, [], { cwd, env: { ...process.env, ...env }, stdio: ['pipe', 'pipe', 'inherit'] })
        this.rest = Buffer.alloc(0)
        this.waiting = new Map()
        this.found = new Map() // uri -> { diagnostics, count }
        this.shown = []
        this.versions = new Map()
        this.next = 1
        this.encodings = encodings
        this.gone = new Promise(done => this.child.on('exit', code => done(code)))
        this.child.stdout.on('data', data => this.read(data))
    }

    read(data) {
        this.rest = Buffer.concat([this.rest, data])
        for (;;) {
            const end = this.rest.indexOf('\r\n\r\n')
            if (end < 0) return
            const length = Number(/Content-Length: (\d+)/.exec(this.rest.subarray(0, end))[1])
            if (this.rest.length < end + 4 + length) return
            const message = JSON.parse(this.rest.subarray(end + 4, end + 4 + length).toString())
            this.rest = this.rest.subarray(end + 4 + length)
            this.take(message)
        }
    }

    take(message) {
        if (message.method === 'textDocument/publishDiagnostics') {
            const { uri, diagnostics } = message.params
            this.found.set(uri, { diagnostics, count: (this.found.get(uri)?.count ?? 0) + 1, at: performance.now() })
        } else if (message.method === 'window/showMessage') {
            this.shown.push(message.params.message)
        } else if (message.id !== undefined && !message.method) {
            this.waiting.get(message.id)?.(message)
            this.waiting.delete(message.id)
        }
    }

    send(message) {
        const body = Buffer.from(JSON.stringify({ jsonrpc: '2.0', ...message }))
        this.child.stdin.write(`Content-Length: ${body.length}\r\n\r\n`)
        this.child.stdin.write(body)
    }

    tell(method, params) {
        this.send({ method, params })
    }

    ask(method, params) {
        const id = this.next++
        return new Promise(done => {
            this.waiting.set(id, message => done(message.error ? { error: message.error } : message.result))
            this.send({ id, method, params })
        })
    }

    async start() {
        const general = this.encodings ? { positionEncodings: this.encodings } : {}
        const hello = await this.ask('initialize', { processId: process.pid, rootUri: null, capabilities: { general } })
        this.tell('initialized', {})
        return hello.capabilities
    }

    open(path, text = readFileSync(path, 'utf8')) {
        const uri = pathToFileURL(path).href
        this.versions.set(uri, 1)
        this.tell('textDocument/didOpen', { textDocument: { uri, languageId: 'crust', version: 1, text } })
        return uri
    }

    // change(uri, text) sends the whole text; change(uri, text, range) only a piece of it
    change(uri, text, range) {
        const version = this.versions.get(uri) + 1
        this.versions.set(uri, version)
        this.tell('textDocument/didChange', { textDocument: { uri, version }, contentChanges: [range ? { range, text } : { text }] })
    }

    save(uri) {
        this.tell('textDocument/didSave', { textDocument: { uri } })
    }

    close(uri) {
        this.tell('textDocument/didClose', { textDocument: { uri } })
    }

    at(uri, line, character) {
        return { textDocument: { uri }, position: { line, character } }
    }

    // Waits until the list of this file passes the check, and gives it back.
    async until(uri, check, ms = 60000) {
        const end = performance.now() + ms
        while (performance.now() < end) {
            const list = this.found.get(uri)?.diagnostics
            if (list && check(list)) return list
            await sleep(5)
        }
        throw new Error(`waited ${ms} ms for ${uri}; last: ${JSON.stringify(this.found.get(uri)?.diagnostics?.map(d => d.message))}`)
    }

    async stop() {
        await this.ask('shutdown', null)
        this.tell('exit', null)
        return this.gone
    }
}
