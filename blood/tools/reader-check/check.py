import sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from driver import *
W = sys.argv[1]
OK = []


def check(name, value, detail=''):
    OK.append(bool(value))
    print(('ok   ' if value else 'FAIL ') + name + ('' if value else f'  {detail}'), flush=True)


def sockets(b):
    return len(b.of('Network.webSocketCreated')) - len(b.of('Network.webSocketClosed'))


def shown(b, selector):
    n = b.node(selector)
    if not n:
        return False
    b.call('CSS.enable')
    style = {p['name']: p['value'] for p in b.call('CSS.getComputedStyleForNode', nodeId=n)['computedStyle']}
    return style.get('visibility') != 'hidden' and style.get('display') != 'none' and style.get('opacity') != '0'


def wheel(b, dy):
    b.call('Input.dispatchMouseEvent', type='mouseWheel', x=700, y=400, deltaX=0, deltaY=dy)
    b.pump(0.6)


def pages():
    world = World(W + '/server', W + '/assets'); b = Browser()
    try:
        b.open(world.url('/search')); b.ready()
        loader = b.loader()
        check('search hydrates', b.title() == 'Search · Inkpipe')
        b.search('dune'); b.text('main', 'Dune volume 02'); b.pump(0.3)
        check('search keeps the GET address', b.where() == '/search?q=dune&source=prowlarr', b.where())
        check('search does not reload', loader == b.loader())
        check('heading focused after a search', b.focused() == ('heading', 'Search'), b.focused())
        check('remote title is text', b.count('main img') == 0 and '&lt;img src=x' in b.html('tbody'))
        check('plain link follows the address', 'href="/search?q=dune&amp;source=prowlarr&amp;plain=1"' in b.html('.island-plain'), b.html('.island-plain'))
        wheel(b, 900)
        check('page is scrolled', b.scroll() > 300, b.scroll())
        # Bringing the link into view scrolls back up; what counts is where the page was left.
        b.call('DOM.scrollIntoViewIfNeeded', nodeId=b.wait('.jobs-slot h2 a')); b.pump(0.5)
        was = b.scroll()
        b.press('.jobs-slot h2 a'); b.text('main', 'Job list'); b.pump(0.3)
        check('jobs page without a reload', loader == b.loader() and b.where() == '/jobs', b.where())
        check('jobs title, heading, focus', b.title() == 'Jobs · Inkpipe' and b.focused() == ('heading', 'Jobs'), (b.title(), b.focused()))
        check('jobs starts at the top', b.scroll() == 0, b.scroll())
        check('jobs paper and no active section', 'data-stock="overview"' in b.html('body')[:80] and b.count('nav [aria-current]') == 0)
        asked = len(b.requests(part='/reader/search'))
        b.back(); b.text('main', 'Dune volume 02'); b.pump(0.6)
        check('back restores query, results, scroll', b.where() == '/search?q=dune&source=prowlarr' and abs(b.scroll() - was) < 2 and was > 0, (b.where(), was, b.scroll()))
        check('back does not ask again', len(b.requests(part='/reader/search')) == asked and loader == b.loader())
        check('search is the active section', b.count('nav a[aria-current=page]') == 1)
        b.back(1); b.text('main', 'Job list'); b.pump(0.3)
        check('forward returns to jobs', b.where() == '/jobs' and loader == b.loader())
        # A deep position, left by history so that no click moves it.
        b.back(); b.text('main', 'Dune volume 02'); b.pump(0.3); wheel(b, 1500); deep = b.scroll()
        b.back(1); b.text('main', 'Job list'); b.pump(0.3)
        b.back(); b.text('main', 'Dune volume 02'); b.pump(0.6)
        check('a deep scroll position comes back', deep > 900 and abs(b.scroll() - deep) < 2, (deep, b.scroll()))
        b.back(1); b.text('main', 'Job list'); b.pump(0.3)
        for _ in range(6):
            b.press('nav a[href="/search"]'); b.wait('main input#q'); b.pump(0.05)
            b.press('.jobs-slot h2 a'); b.text('main', 'Job list'); b.pump(0.05)
        check('one socket after repeated page changes', sockets(b) == 1 and len(b.of('Network.webSocketCreated')) == 1, (sockets(b), len(b.of('Network.webSocketCreated'))))

        # Reload gives the same page.
        b.press('nav a[href="/search"]'); b.wait('main input#q'); b.search('dune'); b.text('main', 'Dune volume 02')
        b.open(world.url('/search?q=dune&source=prowlarr')); b.ready()
        check('reload and share give the same page', 'Dune volume 02' in b.html('main') and b.count('tbody tr') == 60)

        # Loading, cancellation, late answers.
        Fake.search_delay = 1.5
        b.search('first'); b.text('main', 'Searching…')
        check('loading state', True)
        before = len(b.of('Network.loadingFailed'))
        b.press('.jobs-slot h2 a'); b.text('main', 'Job list'); b.pump(0.5)
        check('leaving cancels the search', any(f.get('canceled') for f in b.of('Network.loadingFailed')[before:]))
        Fake.search_delay = 0
        b.press('nav a[href="/search"]'); b.wait('main input#q')
        b.search('nothing'); b.text('main', 'No results for "nothing"')
        check('empty state', True)
        b.pump(1.5)
        check('late answer does not replace the newer one', 'Dune volume' not in b.html('main'))
        b.search('dune'); b.text('main', 'Dune volume 02')
        links = b.count('main a[data-native]')
        check('retained links are server links', links >= 2, links)
        b.press('.bar a.end'); b.ready()
        check('select all is a server page with the ticks', b.count('input.pick[checked]') == 60, b.count('input.pick[checked]'))

        # Downloading is today's form, sent by the browser once.
        b.events.clear()
        b.press('tbody tr:first-child .row-save'); b.pump(2)
        posts = b.requests('POST', '/download/save')
        check('row save is sent once', len(posts) == 1, len(posts))
        print('     save leads to:', b.where(), b.title())
        b.back(); b.ready()
        b.press('.tray .batch-open'); b.pump(0.3)
        check('download sheet opens', shown(b, '#send'))
        check('folders listed, Japanese included', '漫画' in b.html('#send-folder'), b.html('#send-folder'))

        # Live jobs.
        b.open(world.url('/jobs')); b.ready(); b.text('#jobs-counts', 'none')
        b.events.clear()
        Fake.chunk_delay = 0.25
        world.job('Synthetic 漫画 volume')
        seen = set()
        end = time.time() + 20
        while time.time() < end:
            html = b.html('#jobs-list')
            if 'Downloading, ' in html:
                seen.add(html.split('Downloading, ')[1].split('%')[0])
            if 'Complete' in html or 'Failed' in html:
                break
            b.pump(0.1)
        check('progress moves live', len(seen) >= 3, sorted(seen))
        check('job completes live', 'Complete' in b.html('#jobs-list'), b.html('#jobs-list'))
        check('counts follow', '0 active, 1 finished' in b.html('#jobs-counts'), b.html('#jobs-counts'))
        b.press('#jobs .jobs-actions details:first-of-type summary'); b.pump(0.2)
        b.press('#jobs .jobs-actions details:first-of-type button'); b.text('#jobs-counts', 'none'); b.pump(0.8)
        check('clear completed is sent once', len(b.requests('DELETE', '/api/jobs')) == 1, len(b.requests('DELETE', '/api/jobs')))
        check('clear does not reload and closes', b.where() == '/jobs' and b.count('#jobs .jobs-actions details[open]') == 0)
        check('the removal arrived over the socket', 'No jobs yet' in b.html('#jobs-list'))
        check('keyboard stays on the control after a clear', (b.focused() or ('', ''))[1] == 'Clear completed', b.focused())

        # A running job force-cleared.
        Fake.chunk_delay = 1.0
        world.job('Stuck volume'); b.text('#jobs-list', 'Stuck volume')
        b.press('#jobs .jobs-actions details:last-of-type summary'); b.pump(0.2)
        b.events.clear()
        b.press('#jobs .jobs-actions details:last-of-type button'); b.text('#jobs-counts', 'none')
        check('force clear is sent once', len(b.requests('DELETE', '/api/jobs/active')) == 1)
        b.pump(0.5)
        check('keyboard stays on the control after a force clear', (b.focused() or ('', ''))[1] == 'Force clear active', b.focused())
        Fake.chunk_delay = 0.25

        b.pump(1)

        # Keyboard: the skip link and visible focus.
        b.open(world.url('/search')); b.ready()
        b.call('DOM.focus', nodeId=b.wait('a.brand'))
        b.key('Tab', 'Tab', 9)
        check('keyboard reaches the plain link', b.focused() == ('link', 'Plain page'), b.focused())
        b.key('Tab', 'Tab', 9)
        b.key('Enter', 'Enter', 13, text='\r'); b.pump(0.3)
        print('     after Tab, Enter:', b.where(), b.focused())

        check('no console errors or policy violations', not [l for l in b.logs() if 'favicon' not in l], b.logs()[:6])
        b.open(world.url('/search?q=dune&source=prowlarr')); b.ready(); b.shot(W + '/wide.png')
        b.viewport(390, 760); b.pump(0.5); b.shot(W + '/narrow.png')
        overflow = b.call('Page.getLayoutMetrics')['cssContentSize']['width']
        check('no sideways scroll on a narrow screen', overflow <= 390, overflow)
        b.press('.jobs-button'); b.pump(0.4); b.shot(W + '/narrow-jobs.png')
        check('jobs panel opens on a narrow screen', shown(b, '#jobs'))
        b.viewport(1280, 900)

        # The server goes away and comes back.
        b.events.clear(); b.open(world.url('/jobs')); b.ready()
        # The socket has to have been up for its return to be a reconnection.
        b.until(lambda: b.of('Network.webSocketHandshakeResponseReceived'), 'connected'); b.pump(0.5)
        b.events.clear()
        stop(world.server)
        b.pump(18)
        check('disconnected is shown', shown(b, '#jobs-live .lost'), b.html('#jobs-live'))
        world.start()
        b.until(lambda: len(b.of('Network.webSocketHandshakeResponseReceived')) >= 1, 'reconnected', 20)
        b.pump(1)
        check('reconnects', not shown(b, '#jobs-live .lost'), b.html('#jobs-live'))
        check('one socket after reconnecting', len(b.of('Network.webSocketHandshakeResponseReceived')) == 1)
        check('reconnection asks for the notice', len(b.requests(part='/reader/jobs')) >= 1)
        Fake.chunk_delay = 0.05
        world.job('After restart'); b.text('#jobs-list', 'After restart')
        check('updates resume', True)
        errors = [l for l in b.logs() if 'WebSocket' not in l and 'favicon' not in l and 'ERR_CONNECTION_REFUSED' not in l]
        check('no other errors', not errors, errors[:5])

        # The server comes back with the switch off: an open page must not stay dead.
        b.open(world.url('/search?q=dune&source=prowlarr')); b.ready(); b.pump(1)
        stop(world.server); world.wasm = False; b.pump(1); world.start()
        try:
            b.until(lambda: 'plain=1' in b.where(), 'the plain page', 25)
        except TimeoutError:
            pass
        b.pump(1.5)
        check('a restart without the reader loads the plain page',
              b.where() == '/search?q=dune&source=prowlarr&plain=1' and not b.node('.island') and 'Dune volume 02' in b.html('main'),
              (b.where(), b.html('main')[:200]))
    finally:
        b.close(); world.close()


def fallbacks():
    world = World(W + '/server', W + '/assets')
    for mode in ['scripts off', 'wasm blocked', 'scripts blocked']:
        b = Browser()
        try:
            if mode == 'scripts off':
                b.call('Emulation.setScriptExecutionDisabled', value=True)
            else:
                b.call('Network.setBlockedURLs', urls=['*.wasm'] if mode == 'wasm blocked' else ['*.js'])
            b.open(world.url('/search')); b.wait('main input#q'); b.pump(0.5)
            b.search('dune'); b.text('main', 'Dune volume 02', 10); b.pump(0.3)
            check(f'{mode}: the form searches', b.where().startswith('/search?q=dune'), b.where())
            b.events.clear()
            b.press('tbody tr:first-child .row-save'); b.pump(1.5)
            check(f'{mode}: save is sent once', len(b.requests('POST', '/download/save')) == 1)
            b.open(world.url('/search')); b.wait('main input#q'); b.pump(0.3)
            b.press('.jobs-slot h2 a'); b.text('main', 'Job list'); b.pump(0.3)
            check(f'{mode}: the jobs link works', b.where() == '/jobs')
            b.press('#jobs .jobs-actions details:first-of-type summary'); b.pump(0.2)
            b.events.clear()
            b.press('#jobs .jobs-actions details:first-of-type button'); b.pump(1.5)
            posts = b.requests('POST', '/jobs/clear')
            check(f'{mode}: clear is sent once, by the form', len(posts) == 1 and not b.requests('DELETE'), (len(posts), b.where()))
            if mode != 'scripts blocked':
                b.open(world.url('/jobs')); b.wait('main'); b.pump(0.3); b.shot(W + f'/{mode.replace(" ", "-")}.png')
        finally:
            b.close()
    world.close()


for part in sys.argv[2:] or ['pages', 'fallbacks']:
    try:
        globals()[part]()
    except Exception as error:
        check(part + ' ran to the end', False, repr(error)[:900])
print(sum(OK), 'of', len(OK), 'checks passed')
