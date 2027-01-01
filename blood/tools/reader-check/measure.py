import gzip, json, re, statistics, subprocess, sys, time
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


def hydrated(b):
    return b.node('.island[data-bw-hydrated] #jobs-live')


def timed(b, act, check):
    start = clock()
    act()
    end = start + 60
    while clock() < end:
        if check():
            return (clock() - start) * 1000
        b.pump(0.002)
    raise TimeoutError(str(b.logs()[-3:]))


def paint(b):
    marks = {}
    for e in b.of('Page.lifecycleEvent'):
        if e['name'] in ('init', 'firstContentfulPaint'):
            marks[(e['loaderId'], e['name'])] = e['timestamp']
    loader = b.loader()
    return (marks[(loader, 'firstContentfulPaint')] - marks[(loader, 'init')]) * 1000


def loaded(b):
    loader = b.loader()
    return any(e['name'] == 'load' and e['loaderId'] == loader for e in b.of('Page.lifecycleEvent'))


def run(world, new, profile):
    b = Browser()
    try:
        b.call('Page.setLifecycleEventsEnabled', enabled=True)
        condition(b, profile)
        out = {}
        ready = (lambda: hydrated(b)) if new else (lambda: loaded(b))
        for name, path, marker in [('jobs', '/jobs', '#jobs-list'), ('search', QUERY, 'tbody tr')]:
            b.open('about:blank'); b.pump(0.2); b.call('Network.clearBrowserCache'); b.events.clear()
            start = clock()
            b.open(world.url(path))
            while not (b.node(marker) and ready()):
                assert clock() - start < 60, (name, b.logs()[-3:])
                b.pump(0.002)
            out[f'first visit {name}: ready'] = (clock() - start) * 1000
            b.pump(1.0)
            out[f'first visit {name}: first paint'] = paint(b)
        # A repeat visit, with assets cached.
        b.open('about:blank'); b.pump(0.2); b.events.clear()
        start = clock(); b.open(world.url(QUERY))
        while not (b.node('tbody tr') and ready()):
            assert clock() - start < 60
            b.pump(0.002)
        out['repeat visit search: ready'] = (clock() - start) * 1000
        b.pump(1.5)

        def leave(selector, marker):
            # The link is in view, so the click alone is timed.
            b.call('DOM.scrollIntoViewIfNeeded', nodeId=b.wait(selector)); b.pump(0.4)
            before = b.loader()
            check = (lambda: b.node(marker)) if new else (lambda: b.loader() != before and loaded(b) and b.node(marker))
            value = timed(b, lambda: b.press(selector), check)
            b.pump(1.0)
            return value

        out['page change search to jobs'] = leave('.jobs-slot h2 a', '.jobs-page')
        out['page change jobs to search'] = leave('nav a[href="/search"]', 'main input#q')
        before = b.loader()
        b.wait('input#q')
        check = (lambda: b.node('tbody tr')) if new else (lambda: b.loader() != before and loaded(b) and b.node('tbody tr'))
        out['new search'] = timed(b, lambda: b.search('dune'), check)
        b.pump(1.0)
        before = b.loader()
        check = (lambda: b.node('.jobs-page') is not None and not b.node('tbody tr') and b.node('.jobs-page')) if new else (lambda: b.loader() != before and b.node('.jobs-page'))
        b.call('DOM.scrollIntoViewIfNeeded', nodeId=b.wait('.jobs-slot h2 a')); b.pump(0.3)
        b.press('.jobs-slot h2 a'); b.wait('.jobs-page'); b.pump(1.0)
        before = b.loader()
        check = (lambda: b.node('tbody tr')) if new else (lambda: loaded(b) and b.node('tbody tr'))
        out['back to results'] = timed(b, b.back, check)
        return out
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


def stable(world, rounds=100):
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
            if i in (1, 10, 25, 50, 75, 100):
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
    if 'stable' in chosen:
        stable(worlds[True])
    for label in [name for name in chosen if name != 'stable']:
        results = {False: {}, True: {}}
        for i in range(RUNS):
            for new in ([False, True] if i % 2 == 0 else [True, False]):
                for key, value in run(worlds[new], new, PROFILES[label]).items():
                    results[new].setdefault(key, []).append(value)
        print('==', label, f'(medians of {RUNS}, ms: today / new; range)')
        for key in results[False]:
            a, b_ = results[False][key], results[True][key]
            print(f'{key:34s} {statistics.median(a):8.0f} [{min(a):.0f}-{max(a):.0f}]   {statistics.median(b_):8.0f} [{min(b_):.0f}-{max(b_):.0f}]', flush=True)
finally:
    for world in worlds.values():
        world.close()
