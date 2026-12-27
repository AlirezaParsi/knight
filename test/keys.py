"""Every button of NextBoard's Edit page, as Termux passes it on, and a plain keyboard and finger."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from see import *
D = sys.argv[1] if sys.argv[1:] else home; got = []
snap = lambda name: lambda s, fd: s.save(f'{D}/k-{name}.ppm')
bar = lambda what: lambda s, fd: got.append((what, 'pause' in s.line(s.at)))
Screen.at = 40
U, DN, L, R, SEL, BACK = b'\x1b[A', b'\x1b[B', b'\x1b[D', b'\x1b[C', b'\r', b'\x7f'
def run(steps, rows=49):
    got.clear(); t = 0.3; script = []
    for s in steps:
        if isinstance(s, (int, float)): t += s
        else: script.append((t, s)); t += 0.12
    s, code, *_ = play(81, rows, script); return code, list(got)
print('edit page  ', run([snap('title'), DN, snap('down'), U, SEL, 0.1, bar('Select runs'), R, R, 0.3, snap('right'), U, 0.15, snap('jump'), SEL, 0.1, bar('Select pauses'), snap('pause'), SEL, 0.1, bar('Select goes on'), BACK, 0.1, bar('Back pauses'), BACK, 0.1, snap('home'), DN, DN, SEL]))
print('selecting  ', run([SEL, 0.1, bar('runs'), b'\x1b[1;2C', b'\x1b[1;5D', b'\x1b[H', b'\x1b[F', 0.6, snap('end'), b'\x05\x15\x15', b'\x1b[200~quit q\x1b[201~', 0.1, bar('still runs after a paste'), b'q']))
print('any keyboard', run([b' ', 0.1, bar('space runs'), b'p', 0.1, bar('p pauses'), b' ', 0.1, bar('space goes on'), b'\x03']))
print('finger     ', run([b'\x1b[<0;40;34M\x1b[<0;40;34m', 0.1, bar('beside them: runs'), b'\x1b[<0;40;5M\x1b[<0;40;5m', 0.1, bar('jumps on'), b'q']))
