import gzip, json, os, re, statistics, subprocess, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from driver import *
W = sys.argv[1]
RUNS = 7
PROFILES = {
    'unthrottled': None,
    'slow phone': dict(cpu=4, latency=150, down=1_600_000 / 8, up=750_000 / 8),
    'remote': dict(cpu=1, latency=80, down=10_000_000 / 8, up=5_000_000 / 8),
}
QUERY = '/search?q=dune&source=prowlarr'


def condition(b, profile):
    if profile:
        b.call('Emulation.setCPUThrottlingRate', rate=profile['cpu'])
        b.call('Network.emulateNetworkConditions', offline=False, latency=profile['latency'],
               downloadThroughput=profile['down'], uploadThroughput=profile['up'])


# Both editions are timed with this process's clock, from the input to a frame drawn after the
# content is in the document. A screenshot of one corner is answered once such a frame exists.
def frame(b):
    b.call('Page.captureScreenshot', format='png', clip=dict(x=0, y=0, width=16, height=16, scale=1))


def contentful(b, loader):
    return any(e['name'] == 'firstContentfulPaint' and e['loaderId'] == loader for e in b.of('Page.lifecycleEvent'))


def painted(b, start, marks, before=None):
    """Milliseconds from `start` until each of `marks` has been drawn. With `before`, the
    content is looked for in the document that replaces that one."""
    out, waiting = [], list(marks)
    loader = None
    while waiting:
        assert clock() - start < 90, (waiting, b.logs()[-3:])
        if before and loader is None:
            current = b.loader()
            # A new document is on screen only after its first contentful paint.
            loader = current if current != before and contentful(b, current) else None
        if (not before or loader) and b.node(waiting[0]):
            frame(b)
            out.append((clock() - start) * 1000)
            waiting.pop(0)
        else:
            b.pump(0.002)
    return out


def hydrated(b):
    return b.node('.island[data-bw-hydrated] #jobs-live')


def loaded(b):
    return any(e['name'] == 'load' and e['loaderId'] == b.loader() for e in b.of('Page.lifecycleEvent'))


def live(b, start, new):
    while not (hydrated(b) if new else loaded(b)):
        assert clock() - start < 90, b.logs()[-3:]
        b.pump(0.002)
    return (clock() - start) * 1000


JOBS = '.jobs-page #jobs-list li'
ROWS = ['main tbody tr', 'main .picks .tray']


def run(world, new, profile):
    b = Browser(timing=True)
    try:
        b.call('Page.setLifecycleEventsEnabled', enabled=True)
        condition(b, profile)
        out = {}

        def visit(name, path, marks, labels, cold=True):
            b.open('about:blank'); b.pump(0.3)
            if cold:
                b.call('Network.clearBrowserCache')
            b.events.clear()
            before = b.loader()
            start = clock()
            b.open(world.url(path))
            for label, value in zip(labels, painted(b, start, marks, before)):
                out[f'{name}: {label}'] = value
            out[f'{name}: controls live'] = live(b, start, new)
            b.pump(1.0)

        visit('first visit jobs', '/jobs', [JOBS], ['content'])
        visit('first visit search', QUERY, ROWS, ['first row', 'all rows'])
        visit('repeat visit search', QUERY, ROWS, ['first row', 'all rows'], cold=False)

        def step(act, marks):
            # Only today's pages replace the document.
            before = None if new else b.loader()
            start = clock()
            act()
            values = painted(b, start, marks, before)
            if not new:
                live(b, start, new)
            b.pump(1.0)
            return values

        def press(selector):
            b.call('DOM.scrollIntoViewIfNeeded', nodeId=b.wait(selector)); b.pump(0.4)
            return lambda: b.press(selector)

        out['page change search to jobs'], = step(press('.jobs-slot h2 a'), [JOBS])
        out['page change jobs to search'], = step(press('nav a[href="/search"]'), ['main input#q'])
        b.wait('input#q'); b.pump(0.3)
        out['new search: first row'], out['new search: all rows'] = step(lambda: b.search('dune'), ROWS)
        step(press('.jobs-slot h2 a'), [JOBS])
        out['back to results: first row'], out['back to results: all rows'] = step(b.back, ROWS)
        return out
    finally:
        b.close()


def overhead():
    """What the screenshot that ends each timing costs on an idle page."""
    b = Browser(timing=True)
    try:
        b.pump(0.5)
        values = []
        for _ in range(20):
            start = clock(); frame(b); values.append((clock() - start) * 1000)
        return statistics.median(values)
    finally:
        b.close()


def sizes(world, new):
    seen = {}
    for path in ['/jobs', QUERY]:
        status, headers, body = request(world.port, 'GET', path)
        items = [(path.split('?')[0] + ' document', body)]
        for url in re.findall(r'(?:href|src|data-bw-src)="(/(?:assets|reader)/[^"]+|/(?:htmx\.min|ws|sse)\.js)"', body.decode()):
            items.append((url, request(world.port, 'GET', url)[2]))
        if new:
            boot = [u for u, _ in items if 'boot' in u]
            for name in re.findall(r'blood-(?:net|host)\.[0-9a-f]+\.js', request(world.port, 'GET', boot[0])[2].decode()):
                items.append(('/reader/' + name, request(world.port, 'GET', '/reader/' + name)[2]))
        unique = dict(items)
        seen[path.split('?')[0]] = {k: (len(v), len(gzip.compress(v, 9))) for k, v in unique.items()}
        if new and path == QUERY:
            data = request(world.port, 'GET', '/reader/search?q=dune&source=prowlarr')[2]
            seen['search data answer'] = (len(data), len(gzip.compress(data, 9)))
    return seen


def stable(world, rounds):
    """Memory and DOM size over repeated page changes and searches in one document."""
    b = Browser()
    try:
        b.call('HeapProfiler.enable')
        b.open(world.url('/search')); b.ready(); b.search('dune'); b.text('main', 'Dune volume 02'); b.pump(0.5)

        def sample(label):
            for _ in range(3):
                b.call('HeapProfiler.collectGarbage')
            heap = b.call('Runtime.getHeapUsage')
            dom = b.call('Memory.getDOMCounters')
            print(f"{label:>4}: js heap {heap['usedSize'] / 1e6:.2f} MB, nodes {dom['nodes']}, "
                  f"listeners {dom['jsEventListeners']}, elements {b.count('*')}", flush=True)

        sample(0)
        for i in range(1, rounds + 1):
            b.press('.jobs-slot h2 a'); b.wait('.jobs-page'); b.pump(0.05)
            b.press('nav a[href="/search"]'); b.wait('main input#q'); b.pump(0.05)
            b.search(f'dune {i}'); b.wait('tbody tr'); b.pump(0.05)
            if i in (1, 10, 50, 100, rounds) or i % 250 == 0:
                b.pump(0.5); sample(i)
        documents = [r for r in b.of('Network.requestWillBeSent') if r.get('type') == 'Document']
        print('documents loaded:', len(documents), '| sockets opened:', len(b.of('Network.webSocketCreated')),
              '| errors:', b.logs()[:3])
    finally:
        b.close()


worlds = {False: World(W + '/server', W + '/assets', wasm=False), True: World(W + '/server', W + '/assets')}
try:
    for world in worlds.values():
        Fake.chunk_delay = 0.01
        for i in range(8):
            world.job(f'Synthetic book {i} 漫画')
            end = time.time() + 30
            while any(j['stage'] not in ('DONE', 'FAILED') for j in world.jobs()):
                assert time.time() < end
                time.sleep(0.2)
        print('jobs', [j['stage'] for j in world.jobs()])
    for new in (False, True):
        print('sizes', 'new' if new else 'today', json.dumps(sizes(worlds[new], new)))
    chosen = sys.argv[2:] or [*PROFILES, 'stable']
    print(f'screenshot alone: {overhead():.0f} ms; load {os.getloadavg()[0]:.1f}')
    if 'stable' in chosen:
        stable(worlds[True], int(os.environ.get('ROUNDS', 100)))
    for label in [name for name in chosen if name != 'stable']:
        results = {False: {}, True: {}}
        for i in range(RUNS):
            for new in ([False, True] if i % 2 == 0 else [True, False]):
                for key, value in run(worlds[new], new, PROFILES[label]).items():
                    results[new].setdefault(key, []).append(value)
        print('==', label, f'(medians of {RUNS}, ms: today / new; range; load {os.getloadavg()[0]:.1f})')
        for key in results[False]:
            a, b_ = results[False][key], results[True][key]
            print(f'{key:34s} {statistics.median(a):8.0f} [{min(a):.0f}-{max(a):.0f}]   {statistics.median(b_):8.0f} [{min(b_):.0f}-{max(b_):.0f}]', flush=True)
finally:
    for world in worlds.values():
        world.close()
