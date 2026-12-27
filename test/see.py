"""Runs the game in a terminal device and keeps what a screen would show."""
import pty, os, time, fcntl, termios, struct, select, re, tempfile, sys
home = tempfile.mkdtemp()
EXE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../target/release/knight")
TOK = re.compile(r'\x1b\[(\??[\d;]*)([A-Za-z])|(.)', re.S)
class Screen:
    def __init__(s, cols, rows): s.c, s.r = cols, rows; s.px = {}; s.text = {}; s.x = s.y = 0; s.fg = s.bg = (0, 0, 0); s.rest = ''
    def feed(s, d):
        d = s.rest + d; cut = d.rfind('\x1b'); s.rest = ''
        if cut >= 0 and not re.match(r'\x1b\[\??[\d;]*[A-Za-z]', d[cut:]): s.rest = d[cut:]; d = d[:cut]
        for a, k, ch in TOK.findall(d):
            if k == 'H': y, x = (a.split(';') + ['1'])[:2] if a else (1, 1); s.y, s.x = int(y) - 1, int(x) - 1
            elif k == 'm':
                v = [int(n or 0) for n in a.split(';')]
                if v[0] == 38: s.fg = tuple(v[2:])
                elif v[0] == 48: s.bg = tuple(v[2:])
            elif k == 'J': s.px.clear(); s.text.clear()
            elif k == 'K':
                for x in range(s.x, s.c): s.text.pop((x, s.y), None)
            elif ch == '▀': s.px[s.x, s.y * 2] = s.fg; s.px[s.x, s.y * 2 + 1] = s.bg; s.x += 1
            elif ch and ch >= ' ': s.text[s.x, s.y] = ch; s.x += 1
    def line(s, y): return ''.join(s.text.get((x, y), ' ') for x in range(s.c)).rstrip()
    def save(s, f): h = (s.r - 1) * 2; open(f, 'wb').write(b'P6 %d %d 255\n' % (s.c, h) + b''.join(bytes(s.px.get((x, y), (255, 0, 255))) for y in range(h) for x in range(s.c)))
def play(cols, rows, script, keep=home):
    pid, fd = pty.fork()
    if pid == 0: os.environ['HOME'] = keep; os.execv(EXE, ['knight'])
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))
    s = Screen(cols, rows); t = time.time(); n = 0; size = 0; dec = __import__('codecs').getincrementaldecoder('utf-8')('replace'); cpu = 0
    while True:
        if n < len(script) and time.time() - t > script[n][0]:
            a = script[n][1]; n += 1
            if callable(a): a(s, fd)
            else: os.write(fd, a)
        if select.select([fd], [], [], 0.004)[0]:
            try: d = os.read(fd, 1 << 16)
            except OSError: break
            size += len(d); s.feed(dec.decode(d))
        if time.time() - t > 30: os.kill(pid, 9); print('BAD  does not end'); break
    _, code, use = os.wait4(pid, 0); dt = time.time() - t
    return s, code, size / dt / 1024, (use.ru_utime + use.ru_stime) / dt * 100
