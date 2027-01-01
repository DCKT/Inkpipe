"""Drives the installed Chrome over a DevTools pipe. Standard library only; no script is
injected into any page. Every provider is a loopback stand-in."""
import base64, http.client, http.server, json, os, select, shutil, signal, subprocess, tempfile, threading, time
from time import perf_counter as clock

CHROME = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
# The server can reach this machine and nothing else, whatever a setting or a mirror says.
LOOPBACK = '(version 1)(allow default)(deny network-outbound (remote ip))(allow network-outbound (remote ip "localhost:*"))'

HOSTILE = '<img src=x onerror=alert(1)> 日本語の長い題名 ' + 'とても長い' * 12
RELEASES = [{'title': HOSTILE if i == 1 else f'Dune volume {i:02d} (synthetic)', 'guid': f'g{i}', 'size': 1572864 * (i + 1),
             'seeders': (i * 17) % 140, 'indexer': 'synthetic', 'publishDate': '2026-12-20T00:00:00Z',
             'magnetUrl': f'magnet:?xt=urn:btih:{i:040d}', 'categories': [{'id': 7000, 'name': 'Books'}]} for i in range(60)]


class Fake(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    search_delay = 0.0
    chunk_delay = 0.25

    def log_message(self, *args):
        pass

    def reply(self, body, kind='application/json', status=200):
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(status)
        self.send_header('Content-Type', kind)
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        try:
            if self.path.startswith('/api/v1/search'):
                time.sleep(Fake.search_delay)
                self.reply(RELEASES if 'nothing' not in self.path else [])
            elif self.path.startswith('/dyn/api/fast_download.json'):
                self.reply({'download_url': f'http://127.0.0.1:{self.server.server_port}/book.EPUB?cdn=x'})
            elif self.path.startswith('/book.EPUB'):
                self.send_response(200)
                self.send_header('Content-Length', str(16 * 8192))
                self.end_headers()
                for _ in range(16):
                    time.sleep(Fake.chunk_delay)
                    self.wfile.write(b'x' * 8192)
                    self.wfile.flush()
            elif '?ls' in self.path:
                self.reply({'dirs': [{'href': 'Manga/'}, {'href': '%E6%BC%AB%E7%94%BB/'}], 'files': [], 'perms': ['read', 'write']})
            else:
                self.reply({}, status=404)
        except (BrokenPipeError, ConnectionResetError):
            pass

    def upload(self):
        left = int(self.headers.get('Content-Length', 0))
        size = left
        while left:
            left -= len(self.rfile.read(min(left, 65536)))
        self.reply({'status': 'ok', 'filesz': size, 'fileurl': '/books/book.epub'}, status=201)

    do_POST = upload
    do_PUT = upload


def stop(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


def request(port, method, path, body=None, headers={}):
    connection = http.client.HTTPConnection('127.0.0.1', port, timeout=20)
    try:
        head = {'Origin': f'http://127.0.0.1:{port}', **headers}
        connection.request(method, path, body=body, headers=head)
        answer = connection.getresponse()
        return answer.status, dict(answer.getheaders()), answer.read()
    finally:
        connection.close()


class World:
    """The fake providers, a disposable data directory and one server."""

    def __init__(self, binary, assets, wasm=True, port=0):
        self.binary, self.assets, self.wasm = binary, assets, wasm
        self.fake = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Fake)
        self.fake.daemon_threads = True
        self.fake.handle_error = lambda *_: None  # Chrome resets connections it no longer needs.
        threading.Thread(target=self.fake.serve_forever, daemon=True).start()
        self.data = os.path.realpath(tempfile.mkdtemp(prefix='inkpipe-reader-data-'))
        self.server = None
        self.port = port
        self.start()
        base = f'http://127.0.0.1:{self.fake.server_port}'
        settings = {'prowlarr': {'url': base, 'apiKey': 'synthetic-prowlarr'},
                    'annasArchive': {'baseUrl': base, 'apiKey': 'synthetic-annas'},
                    'copyparty': {'url': base, 'uploadPath': '/books', 'password': 'synthetic'}}
        status, _, body = request(self.port, 'POST', '/api/settings/import', json.dumps(settings),
                                  {'Content-Type': 'application/json'})
        assert status == 200, body

    def start(self):
        env = {'PATH': os.environ['PATH'], 'PORT': str(self.port), 'INKPIPE_DATA_DIR': self.data,
               'INKPIPE_ASSET_DIR': self.assets}
        if self.wasm:
            env['INKPIPE_WASM_UI'] = '1'
        self.log = open(os.path.join(self.data, 'server.log'), 'ab')
        self.server = subprocess.Popen(['sandbox-exec', '-p', LOOPBACK, self.binary], env=env,
                                       stdout=subprocess.PIPE, stderr=self.log)
        if not select.select([self.server.stdout], [], [], 20)[0]:
            raise TimeoutError('server')
        self.port = int(self.server.stdout.readline())

    def url(self, path):
        return f'http://127.0.0.1:{self.port}{path}'

    def job(self, title='Synthetic book'):
        form = {'items': [{'md5': '0' * 32, 'title': title, 'author': None, 'extension': None, 'size': None,
                           'language': None, 'coverUrl': None}]}
        status, _, body = request(self.port, 'POST', '/api/annas-archive/download', json.dumps(form),
                                  {'Content-Type': 'application/json'})
        assert status in (200, 202), (status, body)

    def jobs(self):
        return json.loads(request(self.port, 'GET', '/api/jobs')[2])['jobs']

    def close(self):
        stop(self.server)
        self.fake.shutdown()
        shutil.rmtree(self.data, ignore_errors=True)


class Browser:
    def __init__(self, timing=False):
        """`timing` draws frames as soon as they are asked for and keeps no accessibility tree,
        so that neither adds to what is timed."""
        self.profile = tempfile.mkdtemp(prefix='inkpipe-reader-chrome-')
        args = [CHROME, '--remote-debugging-pipe', '--headless=new', '--user-data-dir=' + self.profile,
                '--disable-sync', '--disable-component-update', '--no-default-browser-check', '--no-first-run',
                '--disable-features=OptimizationHints,MediaRouter,AutofillServerCommunication,Translate',
                '--disable-gpu', '--disable-breakpad', '--disable-extensions', '--disable-background-networking',
                '--disable-default-apps', '--no-proxy-server', '--disable-domain-reliability',
                '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', '--window-size=1280,900', 'about:blank']
        if timing:
            args[1:1] = ['--disable-frame-rate-limit', '--disable-gpu-vsync']
        read, self.w = os.pipe()
        self.r, write = os.pipe()

        def prepare():
            a, b = os.dup(read), os.dup(write)
            os.dup2(a, 3)
            os.dup2(b, 4)

        self.process = subprocess.Popen(args, close_fds=False, preexec_fn=prepare, stderr=subprocess.DEVNULL)
        os.close(read)
        os.close(write)
        self.buffer, self.events, self.n, self.session = b'', [], 0, None
        self.version = self.call('Browser.getVersion')['product']
        target = self.call('Target.createTarget', url='about:blank')['targetId']
        self.session = self.call('Target.attachToTarget', targetId=target, flatten=True)['sessionId']
        for domain in ['Page', 'Runtime', 'Network', 'DOM', 'Log', 'Performance'] + ['Accessibility'] * (not timing):
            self.call(domain + '.enable')
        self.viewport(1280, 900)

    def viewport(self, width, height):
        self.call('Emulation.setDeviceMetricsOverride', width=width, height=height, deviceScaleFactor=1, mobile=width < 600)

    def message(self, limit):
        while b'\0' not in self.buffer:
            if not select.select([self.r], [], [], limit)[0]:
                return None
            block = os.read(self.r, 1 << 17)
            if not block:
                raise EOFError()
            self.buffer += block
        data, self.buffer = self.buffer.split(b'\0', 1)
        return json.loads(data)

    def call(self, method, **params):
        self.n += 1
        message = {'id': self.n, 'method': method, 'params': params}
        if self.session and not method.startswith(('Browser.', 'Target.')):
            message['sessionId'] = self.session
        os.write(self.w, json.dumps(message).encode() + b'\0')
        while True:
            item = self.message(30)
            if item is None:
                raise TimeoutError(method)
            if item.get('id') == self.n:
                if 'error' in item:
                    raise RuntimeError(method, item['error'])
                return item['result']
            self.events.append(item)

    def pump(self, seconds):
        end = clock() + seconds
        while clock() < end:
            item = self.message(max(0.001, end - clock()))
            if item:
                self.events.append(item)

    def of(self, name):
        return [e['params'] for e in self.events if e.get('method') == name]

    def logs(self):
        out = []
        for p in self.of('Log.entryAdded'):
            out.append(p['entry']['text'][:300] + ' ' + p['entry'].get('url', ''))
        for p in self.of('Runtime.exceptionThrown'):
            d = p['exceptionDetails']
            out.append(d.get('exception', {}).get('description', d['text'])[:300])
        for p in self.of('Runtime.consoleAPICalled'):
            out.append(' '.join(str(v.get('value', v.get('description', ''))) for v in p['args'])[:300])
        return out

    def requests(self, method=None, part=''):
        return [p['request'] for p in self.of('Network.requestWillBeSent')
                if part in p['request']['url'] and (method is None or p['request']['method'] == method)]

    def node(self, selector):
        try:
            root = self.call('DOM.getDocument', depth=0)['root']['nodeId']
            return self.call('DOM.querySelector', nodeId=root, selector=selector)['nodeId']
        except RuntimeError as error:
            if 'node' in str(error).lower() or 'document' in str(error).lower():
                return 0
            raise

    def count(self, selector):
        root = self.call('DOM.getDocument', depth=0)['root']['nodeId']
        return len(self.call('DOM.querySelectorAll', nodeId=root, selector=selector)['nodeIds'])

    def html(self, selector='body'):
        n = self.node(selector)
        try:
            return self.call('DOM.getOuterHTML', nodeId=n)['outerHTML'] if n else ''
        except RuntimeError:
            return ''

    def until(self, check, what, limit=8):
        end = clock() + limit
        while clock() < end:
            value = check()
            if value:
                return value
            self.pump(0.005)
        raise TimeoutError(what, self.logs()[-6:], self.html('main')[:600])

    def wait(self, selector, limit=8):
        return self.until(lambda: self.node(selector), selector, limit)

    def text(self, selector, text, limit=8):
        return self.until(lambda: text in self.html(selector), f'{text!r} in {selector}', limit)

    def open(self, url):
        self.call('Page.navigate', url=url)

    def ready(self):
        # The live line is drawn only by the running page.
        self.wait('.island[data-bw-hydrated] #jobs-live')

    def press(self, selector, **extra):
        n = self.wait(selector)
        self.call('DOM.scrollIntoViewIfNeeded', nodeId=n)
        quad = self.call('DOM.getBoxModel', nodeId=n)['model']['border']
        point = dict(x=sum(quad[::2]) / 4, y=sum(quad[1::2]) / 4, button='left', clickCount=1, **extra)
        for kind in ['mousePressed', 'mouseReleased']:
            self.call('Input.dispatchMouseEvent', type=kind, **point)

    def key(self, key, code, number, modifiers=0, text=None):
        down = dict(type='keyDown' if text else 'rawKeyDown', key=key, code=code, modifiers=modifiers,
                    windowsVirtualKeyCode=number)
        if text:
            down['text'] = text
        self.call('Input.dispatchKeyEvent', **down)
        self.call('Input.dispatchKeyEvent', type='keyUp', key=key, code=code, windowsVirtualKeyCode=number)

    def search(self, query):
        n = self.wait('input#q')
        self.call('DOM.focus', nodeId=n)
        self.call('Input.dispatchKeyEvent', type='rawKeyDown', key='a', code='KeyA', modifiers=4, commands=['selectAll'])
        self.call('Input.dispatchKeyEvent', type='keyUp', key='a', code='KeyA')
        self.call('Input.insertText', text=query)
        self.key('Enter', 'Enter', 13, text='\r')

    def where(self):
        try:
            history = self.call('Page.getNavigationHistory')
        except RuntimeError:  # Between two documents.
            return ''
        url = history['entries'][history['currentIndex']]['url']
        return '/' + url.split('/', 3)[-1]

    def back(self, offset=-1):
        history = self.call('Page.getNavigationHistory')
        self.call('Page.navigateToHistoryEntry', entryId=history['entries'][history['currentIndex'] + offset]['id'])

    def title(self):
        history = self.call('Page.getNavigationHistory')
        return history['entries'][history['currentIndex']]['title']

    def loader(self):
        return self.call('Page.getFrameTree')['frameTree']['frame']['loaderId']

    def focused(self):
        tree = self.call('Accessibility.getFullAXTree')['nodes']
        for node in tree:
            for prop in node.get('properties', []):
                if prop['name'] == 'focused' and prop['value']['value'] and node['role']['value'] != 'RootWebArea':
                    return node['role']['value'], node.get('name', {}).get('value', '')
        return None

    def scroll(self):
        return self.call('Page.getLayoutMetrics')['cssVisualViewport']['pageY']

    def shot(self, path):
        data = self.call('Page.captureScreenshot', format='png')['data']
        with open(path, 'wb') as out:
            out.write(base64.b64decode(data))

    def close(self):
        stop(self.process)
        os.close(self.w)
        os.close(self.r)
        shutil.rmtree(self.profile, ignore_errors=True)
