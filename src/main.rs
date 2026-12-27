//! A knight runs through the terminal. One pixel of the art is half a letter: ▀ has the upper pixel's color, its background the lower one's.
//! Only letters that changed are written again, that is what makes it fast. The game itself goes 240 steps a second, however many pictures are made of it.
use std::{collections::VecDeque, fmt::Write as _, fs, io::{Read, Write}, process::{Command, Stdio}, sync::mpsc, thread, time::{Duration, Instant}};

type Px = [u8; 3];
const fn hex(c: u32) -> Px { [(c >> 16) as u8, (c >> 8) as u8, c as u8] }
/// The letters of the sprites are colors, a dot is nothing.
fn color(c: u8) -> Option<Px> {
    Some(hex(match c {
        b'k' => 0x1B1426, b's' => 0xC9D3E0, b'S' => 0x8493AB, b'w' => 0xF7FAFD, b'r' => 0xE0485A, b'R' => 0xA32A42, b'y' => 0xFFCF45, b'o' => 0xE8932F, b'b' => 0x7A4A2B, b'B' => 0x54301F,
        b'f' => 0xF2B98A, b'g' => 0x58B848, b'd' => 0x3C8C3F, b'h' => 0xA6E86B, b't' => 0x1F5A46, b'T' => 0x174637, b'u' => 0x2B7A58, b'p' => 0x8E6BFF, b'P' => 0x5B3FC4, b'c' => 0x7FE3FF, b'e' => 0x2E9FD0, _ => return None,
    }))
}
const KNIGHT: &str = "\
.....rrr..........
....rrrkkkkk......
...RRrksssssk.....
.....ksswsssSk....
.....kswssssSk....
.....kskkkkkkk....
.....kskwkkwkk..w.
.....kSssssSSk.ww.
..RR..kSSSSSk..ww.
.RRrkkkyyyykkk.ww.
RRrkssksswsskSkww.
RRrkSSksssssSkfwk.
Rrr.kfkyyyyykkyyyk
Rrr..kksSksSk..b..
";
/// Under him: standing or in the air, then the two steps of running.
const LEGS: [&str; 3] = ["RRr...kSSkSSk..b..\n.Rr...kSk.kSk.....\n......kkkkkkkk....", "RRr..kSSk.kSSk.b..\n.Rr.kSk....kSSk...\n....kkk.....kkk...", "RRr...kSSSSk...b..\n.Rr....kSSk.......\n.......kkkkk......"];
const SLIME: &str = "\
.....kkkkkk.....
...kkggggggkk...
..kghhggggggdk..
.kghhggggggggdk.
.kghggggggggggk.
kgggkkgggkkgggdk
kgggkwgggkwgggdk
kgggggggggggggdk
kggggkkkkkggggdk
kdgggggggggggddk
.kkddddddddddkk.
...kkkkkkkkkk...";
/// As it turns.
const COIN: [&str; 3] = ["..kkkk..\n.kyyyok.\nkyywyyok\nkywyoyok\nkyyyoyok\nkyyooyok\n.kyyook.\n..kkkk..", "...kk...\n..kyok..\n.kywyok.\n.kyyook.\n.kyyook.\n.kyyook.\n..kyok..\n...kk...", "...kk...\n..kyok..\n..kyok..\n..kyok..\n..kyok..\n..kyok..\n..kyok..\n...kk..."];
const PINE: &str = "\
......tt......
.....tutt.....
.....tutt.....
....tuuttt....
...tuutttTT...
.....uttt.....
....tuttTT....
...tuutttTT...
..tuutttttTT..
....uutttT....
...tuutttTT...
..tuuttttTTT..
.tuuttttttTTT.
tuutttttttTTTT
......bB......
......bB......
......bB......";
const CHEST: &str = "\
...kkkkkkkkkkkk...
..kbbybbbbbbybbk..
.kbbbybbbbbbybbbk.
.kbbbybbbbbbybbbk.
.kyyyyyyyyyyyyyyk.
.kkkkkkkyykkkkkkk.
.kyoyoyyyyyoyoyyk.
.kbyyyyyyyyyyyybk.
.kbbbybkyykbybbbk.
.kbbbybkyykbybbbk.
.kBBBybbkkbbyBBBk.
.kBBBoBBBBBBoBBBk.
..kkkkkkkkkkkkkk..";
const GEM: &str = "\
..kkkkk..
.kcwccck.
kcwccceck
kkkkkkkkk
.kcceeek.
..kceek..
...kek...
....k....";
const BAT: [&str; 2] = ["\
k..............k
kk...k....k...kk
kPk..kkkkkk..kPk
kPPkkppppppkkPPk
.kPPpwkppwkpPPk.
..kkkppppppkkk..
.....kpwwpk.....
......kkkk......", "\
.....k....k.....
.....kkkkkk.....
..kkkppppppkkk..
.kPPpwkppwkpPPk.
kPPPkppppppkPPPk
kPk..kpwwpk..kPk
kk....kkkk....kk
k..............k"];
const SMALL_COIN: &str = ".yyo.\nywyyo\nyyyoo\nyyyoo\n.ooo.";
/// Three by five, a line after the other.
fn letter(c: char) -> u16 {
    match c {
        'A' => 0b010_101_111_101_101, 'B' => 0b110_101_110_101_110, 'C' => 0b011_100_100_100_011, 'D' => 0b110_101_101_101_110, 'E' => 0b111_100_110_100_111, 'F' => 0b111_100_110_100_100, 'G' => 0b011_100_101_101_011,
        'H' => 0b101_101_111_101_101, 'I' => 0b111_010_010_010_111, 'K' => 0b101_101_110_101_101, 'L' => 0b100_100_100_100_111, 'M' => 0b101_111_111_101_101, 'N' => 0b110_101_101_101_101,
        'O' => 0b010_101_101_101_010, 'P' => 0b110_101_110_100_100, 'Q' => 0b010_101_101_110_011, 'R' => 0b110_101_110_101_101, 'S' => 0b011_100_010_001_110, 'T' => 0b111_010_010_010_010, 'U' => 0b101_101_101_101_111,
        'V' => 0b101_101_101_101_010, 'W' => 0b101_101_111_111_101, '0' => 0b111_101_101_101_111, '1' => 0b010_110_010_010_111, '2' => 0b110_001_010_100_111, '3' => 0b110_001_010_001_110,
        '4' => 0b101_101_111_001_001, '5' => 0b111_100_110_001_110, '6' => 0b011_100_111_101_111, '7' => 0b111_001_010_010_010, '8' => 0b111_101_111_101_111, '9' => 0b111_101_111_001_110,
        '!' => 0b010_010_010_000_010, '>' => 0b100_010_001_010_100, _ => 0,
    }
}
const WHITE: Px = hex(0xF7FAFD);
const INK: Px = hex(0x1B1426);
const GOLD: Px = hex(0xFFCF45);
const SKY_BLUE: Px = hex(0x7FE3FF);

struct Picture { w: i32, h: i32, px: Vec<Px>, dark: f32 }
fn mix(a: Px, b: Px, t: f32) -> Px { std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8) }
impl Picture {
    fn new(w: i32, h: i32) -> Self { Picture { w, h, px: vec![[0; 3]; (w * h) as usize], dark: 0.0 } }
    fn set(&mut self, x: i32, y: i32, c: Px) { if x >= 0 && y >= 0 && x < self.w && y < self.h { self.px[(y * self.w + x) as usize] = if self.dark > 0.0 { mix(c, hex(0x101840), self.dark) } else { c } } }
    fn column(&mut self, x: i32, from: i32, to: i32, c: Px) { for y in from..to { self.set(x, y, c) } }
    /// [how]: what becomes of a color.
    fn paint<'a>(&mut self, lines: impl Iterator<Item = &'a str>, x: i32, y: i32, how: impl Fn(Px) -> Px) {
        for (j, line) in lines.enumerate() { for (i, c) in line.bytes().enumerate() { if let Some(c) = color(c) { self.set(x + i as i32, y + j as i32, how(c)) } } }
    }
    fn sprite(&mut self, s: &str, x: i32, y: i32) { self.paint(s.lines(), x, y, |c| c) }
    fn text(&mut self, s: &str, x: i32, y: i32, big: i32, c: Px) {
        for (dx, dy, c) in [(-1, 0, INK), (1, 0, INK), (0, -1, INK), (0, 1, INK), (1, 1, INK), (0, 0, c)] {
            for (n, l) in s.chars().enumerate() { let l = letter(l); for b in 0..15 { if l >> (14 - b) & 1 == 1 { for k in 0..big * big { self.set(x + dx + (n as i32 * 4 + b % 3) * big + k % big, y + dy + b / 3 * big + k / big, c) } } } }
        }
    }
    fn middle(&mut self, s: &str, y: i32, big: i32, c: Px) { self.text(s, (self.w - (s.len() as i32 * 4 - 1) * big) / 2, y, big, c) }
}

// ---- the time of day: one after the other, and the way between them

struct Sky { sky: [u32; 9], hills: [u32; 2], sun: u32, stars: f32, dark: f32 }
const DAYS: [Sky; 4] = [
    Sky { sky: [0x1C1B4B, 0x2A2465, 0x42307E, 0x663C8E, 0x924B8F, 0xC06182, 0xE58272, 0xF7AA6B, 0xFFD07E], hills: [0x7A3F86, 0x4B2C6B], sun: 0xFFF3C4, stars: 0.8, dark: 0.0 },
    Sky { sky: [0x0B1030, 0x10173F, 0x16204F, 0x1D2B60, 0x253871, 0x2F4781, 0x3A5890, 0x486B9E, 0x587EAA], hills: [0x1B2A5C, 0x152046], sun: 0xE8EEF8, stars: 1.0, dark: 0.45 },
    Sky { sky: [0x2B3A78, 0x46498C, 0x6A589C, 0x9168A4, 0xB87AA6, 0xD98FA2, 0xF0A99B, 0xFBC79A, 0xFFE3A8], hills: [0x8A5C94, 0x553D78], sun: 0xFFE9B0, stars: 0.3, dark: 0.1 },
    Sky { sky: [0x2F78C8, 0x3F8AD4, 0x539CDE, 0x69AEE6, 0x80BFEC, 0x98CEF1, 0xB0DCF5, 0xC8E8F8, 0xDDF2FB], hills: [0x6FA8A0, 0x4C8A7E], sun: 0xFFF7D6, stars: 0.0, dark: 0.0 },
];

// ---- the game: pixels and seconds, y is the height above the grass

const STEP: f32 = 1.0 / 240.0;
const UP: f32 = 66.0;
const DOWN: f32 = 125.0;
struct Rng(u32);
impl Rng { fn next(&mut self, from: f32, to: f32) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; from + (to - from) * (self.0 % 1000) as f32 / 1000.0 } }
#[derive(Clone, Copy, PartialEq)] enum Kind { Slime, Bat, Chest }
#[derive(Clone, Copy)] struct Thing { x: f32, kind: Kind, look: u32 }
struct Coin { x: f32, h: f32, gem: bool }
struct Bit { x: f32, y: f32, vx: f32, vy: f32, left: f32, c: Px }
struct Game {
    gone: f32, time: f32, at: f32, to: f32, room: f32, y: f32, vy: f32, want: f32, things: VecDeque<Thing>, coins: Vec<Coin>, bits: Vec<Bit>, next: f32, made: u32, got: u32, slain: u32,
    shield: bool, magnet: f32, wings: f32, flapped: bool, said: (&'static str, f32), over: bool, since: f32, rng: Rng,
}
impl Game {
    fn new(seed: u32) -> Self {
        Game { gone: 0.0, time: 0.0, at: 8.0, to: 8.0, room: 40.0, y: 0.0, vy: 0.0, want: 0.0, things: VecDeque::new(), coins: vec![], bits: vec![], next: 90.0, made: 0, got: 0, slain: 0,
            shield: false, magnet: 0.0, wings: 0.0, flapped: false, said: ("", 0.0), over: false, since: 0.0, rng: Rng(seed | 1) }
    }
    fn speed(&self) -> f32 { (42.0 + self.gone / 60.0).min(95.0) }
    fn score(&self) -> u32 { self.gone as u32 / 10 + self.got * 10 + self.slain * 25 }
    /// A tap a moment too early still counts.
    fn jump(&mut self) { self.want = 0.15 }
    /// Down at once, on a slime's head for one.
    fn dive(&mut self) { if self.y > 0.0 { self.vy = self.vy.min(-120.0) } }
    /// Forward or back on the screen.
    fn go(&mut self, by: f32) { self.to = (self.to + by).clamp(2.0, self.room) }
    /// Plays by itself, on the first page and in the tests.
    fn clever(&mut self) { if self.y == 0.0 && self.things.iter().any(|t| t.kind == Kind::Slime && (0.0..self.speed() * 0.2).contains(&(t.x + 3.0 - self.gone - self.at - 12.0))) { self.jump() } }
    fn burst(&mut self, x: f32, y: f32, n: usize, wild: f32, colors: &[u32]) {
        for i in 0..n { if self.bits.len() < 120 {
            let (vx, vy, left) = (self.rng.next(-wild, wild), self.rng.next(0.0, wild * 1.4), self.rng.next(0.25, 0.6));
            self.bits.push(Bit { x, y, vx, vy, left, c: hex(colors[i % colors.len()]) })
        } }
    }
    /// What comes next: never so near that one can not land between two.
    fn build(&mut self) {
        while self.next < self.gone + 200.0 {
            let x = self.next + 40.0;
            self.made += 1;
            let look = self.rng.next(0.0, 3.0) as u32;
            let kind = if self.made % 9 == 5 { Kind::Chest } else if self.made > 6 && self.rng.next(0.0, 1.0) < 0.3 { Kind::Bat } else { Kind::Slime };
            self.things.push_back(Thing { x, kind, look });
            let coins = self.rng.next(0.0, 1.0) < 0.7;
            match kind {
                Kind::Slime if coins => { let gem = self.rng.next(0.0, 1.0) < 0.2; for i in 0..3 { self.coins.push(Coin { x: x - 8.0 + i as f32 * 11.0, h: if i == 1 { 24.0 } else { 18.0 }, gem: gem && i == 1 }) } }
                Kind::Bat if coins => for i in 0..3 { self.coins.push(Coin { x: x - 8.0 + i as f32 * 11.0, h: 4.0, gem: false }) },
                _ => {}
            }
            self.next += self.speed() * 2.0 * UP / DOWN + 30.0 + self.rng.next(0.0, 70.0);
        }
    }
    fn step(&mut self) {
        let t = STEP;
        self.time += t;
        self.said.1 -= t;
        for b in &mut self.bits { b.x += b.vx * t; b.y += b.vy * t; b.vy -= 160.0 * t; b.left -= t }
        self.bits.retain(|b| b.left > 0.0);
        if self.over { self.since += t; self.vy -= DOWN * t; self.y += self.vy * t; return }
        self.gone += self.speed() * t;
        self.want -= t;
        self.magnet -= t;
        self.wings -= t;
        // back slower than the ground goes by, he never runs backwards
        self.at += (self.to.min(self.room) - self.at).clamp(-38.0 * t, 60.0 * t);
        let me = self.gone + self.at;
        if self.want > 0.0 && (self.y == 0.0 || self.wings > 0.0 && !self.flapped) {
            self.flapped = self.y > 0.0;
            (self.vy, self.want) = (if self.flapped { UP * 0.85 } else { UP }, 0.0);
            self.burst(me + 8.0, self.y, 6, 22.0, if self.flapped { &[0xF7FAFD, 0x7FE3FF] } else { &[0xD8C9A8, 0x8A5636] });
        }
        let was = self.y;
        self.vy -= DOWN * t;
        self.y = (self.y + self.vy * t).max(0.0);
        if self.y == 0.0 { self.vy = 0.0; self.flapped = false; if was > 0.0 { self.burst(me + 8.0, 0.0, 8, 26.0, &[0xD8C9A8, 0x8A5636, 0xA6E86B]) } }
        self.build();
        while self.things.front().is_some_and(|a| a.x < self.gone - 30.0) { self.things.pop_front(); }
        // smaller than they look: a miss by a hair is a miss
        let touched = self.things.iter().position(|a| match a.kind {
            Kind::Slime => me + 12.0 > a.x + 3.0 && me + 6.0 < a.x + 13.0 && self.y < 9.0,
            Kind::Bat => me + 13.0 > a.x + 2.0 && me + 4.0 < a.x + 14.0 && self.y + 15.0 > bat(self.time) + 1.0 && self.y < bat(self.time) + 7.0,
            Kind::Chest => me + 14.0 > a.x + 2.0 && me + 4.0 < a.x + 16.0 && self.y < 12.0,
        });
        if let Some(i) = touched {
            let a = self.things[i];
            let (x, green) = (a.x + 8.0, [[0x58B848, 0xA6E86B, 0x3C8C3F], [0x2E9FD0, 0x7FE3FF, 0x1F6F9A], [0xE0485A, 0xFF9AA4, 0xA32A42]][a.look as usize % 3]);
            if a.kind == Kind::Chest {
                match self.made / 9 % 3 { _ if self.shield && a.look == 0 => { self.got += 10; self.said = ("10 COINS", 1.6) } 0 => { self.shield = true; self.said = ("SHIELD", 1.6) } 1 => { self.magnet = 12.0; self.said = ("MAGNET", 1.6) } _ => { self.wings = 14.0; self.said = ("WINGS", 1.6) } }
                self.burst(x, 8.0, 24, 50.0, &[0xFFCF45, 0xF7FAFD, 0xE8932F]);
            } else if a.kind == Kind::Slime && self.vy < 0.0 && self.y > 3.0 { // from above: it is flat, and up he goes again
                (self.vy, self.flapped) = (UP * 0.8, false);
                self.slain += 1;
                self.burst(x, 6.0, 20, 45.0, &green);
            } else if self.shield {
                self.shield = false;
                self.burst(x, 10.0, 26, 60.0, &[0x7FE3FF, 0xF7FAFD, 0x2E9FD0]);
            } else {
                (self.over, self.vy) = (true, 55.0);
                self.burst(me + 9.0, self.y + 8.0, 16, 50.0, &[0xE0485A, 0xC9D3E0, 0xFFCF45]);
                return;
            }
            self.things.remove(i);
        }
        let y = self.y;
        if self.magnet > 0.0 { for c in &mut self.coins {
            let (dx, dy) = (me + 5.0 - c.x, y + 5.0 - c.h);
            let far = dx.hypot(dy);
            if far < 48.0 && far > 1.0 { c.x += dx / far * 190.0 * t; c.h += dy / far * 190.0 * t }
        } }
        let mut won = vec![];
        self.coins.retain(|c| { let hit = me + 16.0 > c.x && me < c.x + 8.0 && y < c.h + 8.0 && y + 17.0 > c.h; if hit { won.push((c.x, c.h, c.gem)) } !hit && c.x > self.gone - 10.0 });
        for (x, h, gem) in won {
            self.got += if gem { 5 } else { 1 };
            self.burst(x + 4.0, h + 4.0, if gem { 14 } else { 6 }, 32.0, if gem { &[0x7FE3FF, 0xF7FAFD] } else { &[0xFFCF45, 0xF7FAFD] });
        }
    }

    fn draw(&self, p: &mut Picture) {
        let (w, ground) = (p.w, p.h - 9);
        // a new time of day every 900 pixels, in twelve steps so that not every letter changes in every picture
        let at = self.gone / 900.0;
        let (a, b, t) = (&DAYS[at as usize % 4], &DAYS[(at as usize + 1) % 4], ((at.fract() - 0.6) / 0.4 * 12.0).max(0.0).floor() / 12.0);
        let of = |x: u32, y: u32| mix(hex(x), hex(y), t);
        let stars = a.stars + (b.stars - a.stars) * t;
        p.dark = 0.0;
        for y in 0..ground { let n = (y * 9 / ground.max(1)).clamp(0, 8) as usize; let c = of(a.sky[n], b.sky[n]); for x in 0..w { p.set(x, y, c) } }
        for i in 0..w / 5 {
            let (x, y) = (i * 37 % w, (i * i * 5 + i * 3) % (ground / 2 + 1));
            let shine = stars * [0.45, 0.8, 1.0][i as usize % 3] * if (self.time * 1.5) as i32 % 9 == i % 9 { 0.4 } else { 1.0 };
            let under = p.px[(y * w + x) as usize];
            p.set(x, y, mix(under, WHITE, shine))
        }
        let (cx, cy, sun) = (w * 72 / 100, ground - 30, of(a.sun, b.sun));
        for j in -13i32..=13 { let half = ((180 - j * j) as f32).sqrt() as i32; for x in -half..=half { p.set(cx + x, cy + j, sun) } }
        // what is far away goes by slower
        for (n, amp, base, f1, f2, by) in [(0, 11.0, 22.0, 0.055, 0.13, 0.08), (1, 7.0, 12.0, 0.08, 0.21, 0.2)] {
            let c = of(a.hills[n], b.hills[n]);
            for x in 0..w { let i = (x + (self.gone * by) as i32) as f32; p.column(x, ground - (base + amp * ((i * f1 + 4.0f32).sin() * 0.7 + (i * f2 + 8.0f32).sin() * 0.3)) as i32, ground, c) }
        }
        p.dark = a.dark + (b.dark - a.dark) * t;
        let far = (self.gone * 0.5) as i32;
        for n in far / 47 - 1..=(far + w) / 47 { p.sprite(PINE, n * 47 + n * n * 7 % 19 - far, ground - 17) }
        let gone = self.gone as i32;
        for x in 0..w {
            let i = x + gone;
            p.column(x, ground, p.h, hex(0x6B3F2A));
            p.column(x, ground, ground + 3 + (matches!(i * 7 % 5, 0 | 3)) as i32 + (i * 3 % 7 == 1) as i32, hex(0x58B848));
            p.set(x, ground, hex(0xA6E86B));
            if i / 4 * 31 % 11 == 0 { p.set(x, ground + 6 + i / 4 % 3, hex(0x8A5636)) }
        }
        p.dark = 0.0;
        let beat = (self.time * 8.0) as usize;
        for c in &self.coins { p.sprite(if c.gem { GEM } else { COIN[[0, 1, 2, 1][beat % 4]] }, c.x as i32 - gone, ground - c.h as i32 - 8) }
        for a in &self.things {
            let x = a.x as i32 - gone;
            match a.kind {
                Kind::Chest => p.sprite(CHEST, x, ground - 13),
                Kind::Bat => p.sprite(BAT[beat % 2], x, ground - bat(self.time) as i32 - 8),
                Kind::Slime => { // green, blue or red, and every other moment a little flatter
                    let flat = (beat / 3 + a.look as usize) % 2;
                    p.paint(SLIME.lines().enumerate().filter(|(n, _)| flat == 0 || *n != 3).map(|l| l.1), x, ground - 12 + flat as i32, |[r, g, b]| match a.look { 1 if g > 100 && g > r && g > b => [b, g - 25, g], 2 if g > 100 && g > r && g > b => [g, b, b + 20], _ => [r, g, b] })
                }
            }
        }
        let x = self.at as i32;
        if self.over { // head over heels, out of the picture
            let y = ground - 17 - self.y as i32;
            let all: Vec<&str> = KNIGHT.lines().chain(LEGS[0].lines()).collect();
            p.paint(all.into_iter().rev(), x, y, |c| c)
        } else {
            let run = (self.gone / 7.0) as usize % 2;
            let (legs, y) = if self.y > 0.0 { (0, self.y as i32) } else { (1 + run, -(run as i32)) };
            if self.shield { for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { p.paint(KNIGHT.lines(), x + dx, ground - 17 - y + dy, |_| SKY_BLUE); p.paint(LEGS[legs].lines(), x + dx, ground - 3 - y.max(0) + dy.min(0), |_| SKY_BLUE) } }
            p.sprite(LEGS[legs], x, ground - 3 - y.max(0));
            p.sprite(KNIGHT, x, ground - 17 - y);
        }
        for b in &self.bits { p.set(b.x as i32 - gone, ground - 1 - b.y as i32, b.c) }
    }
    /// What lies over it: points, coins, what he has from the chests.
    fn board(&self, p: &mut Picture) {
        p.text(&self.score().to_string(), 2, 2, 1, WHITE);
        let coins = self.got.to_string();
        let x = p.w - 1 - coins.len() as i32 * 4;
        p.text(&coins, x, 2, 1, GOLD);
        p.sprite(SMALL_COIN, x - 7, 2);
        for (n, (left, most, c)) in [(self.magnet, 12.0, hex(0xE0485A)), (self.wings, 14.0, SKY_BLUE)].into_iter().filter(|x| x.0 > 0.0).enumerate() {
            for i in 0..20 { p.set(2 + i, 9 + n as i32 * 3, if (i as f32) < left / most * 20.0 { c } else { INK }) }
        }
        if self.said.1 > 0.0 { p.middle(self.said.0, 12, 1, GOLD) }
    }
}
/// How high the bat flies.
fn bat(time: f32) -> f32 { 21.0 + (time * 4.0).sin() * 1.9 }

// ---- the terminal

unsafe extern "C" { fn ioctl(fd: i32, what: i32, ...) -> i32; }
/// Columns and rows, again for every picture: the keyboard opens and closes.
fn size() -> (i32, i32) {
    let mut s = [0u16; 4];
    unsafe { ioctl(1, 0x5413, s.as_mut_ptr()) };
    (s[1] as i32, s[0] as i32)
}
/// What is different from the picture before. Letters side by side need no new place, and the same color is not said twice.
fn changes(now: &Picture, before: Option<&Picture>, out: &mut String) {
    let (mut fg, mut bg, mut at) = (None, None, (-1, -1));
    for y in 0..now.h / 2 { for x in 0..now.w {
        let i = (y * 2 * now.w + x) as usize;
        let two = (now.px[i], now.px[i + now.w as usize]);
        if before.is_some_and(|b| (b.px[i], b.px[i + now.w as usize]) == two) { continue }
        if at != (x, y) { let _ = write!(out, "\x1b[{};{}H", y + 1, x + 1); }
        if fg != Some(two.0) { let [r, g, b] = two.0; let _ = write!(out, "\x1b[38;2;{r};{g};{b}m"); fg = Some(two.0) }
        if bg != Some(two.1) { let [r, g, b] = two.1; let _ = write!(out, "\x1b[48;2;{r};{g};{b}m"); bg = Some(two.1) }
        out.push('▀');
        at = (x + 1, y);
    } }
}
fn stty(a: &str) -> String { Command::new("stty").args(a.split(' ')).stdin(Stdio::inherit()).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default() }

// ---- what comes in: a finger, any keyboard, or a page of arrows like NextBoard's

#[derive(Debug, PartialEq)] enum Key { Up, Down, Left(bool), Right(bool), Home, End, Enter, Back, Tap(i32), Flick, Letter(char) }
/// [pasted]: between the marks of a paste, that is no playing.
fn keys(b: &[u8], pasted: &mut bool) -> Vec<Key> {
    let (text, mut all) = (String::from_utf8_lossy(b), vec![]);
    let mut c = text.chars().peekable();
    while let Some(k) = c.next() {
        let key = match k {
            '\x1b' if matches!(c.peek(), Some('[' | 'O')) => {
                c.next();
                let mut how = String::new();
                let end = loop { match c.next() { Some(e @ '@'..='~') => break e, Some(x) => how.push(x), None => break ' ' } };
                let far = how.ends_with(";5"); // with Ctrl
                match end {
                    'A' => Key::Up, 'B' => Key::Down, 'C' => Key::Right(far), 'D' => Key::Left(far), 'H' => Key::Home, 'F' => Key::End,
                    '~' if how == "200" || how == "201" => { *pasted = how == "200"; continue }
                    // pressed is M, let go is m; 64 and more are a finger that moves
                    'M' if how.starts_with('<') => { let n: Vec<i32> = how[1..].split(';').filter_map(|x| x.parse().ok()).collect(); if n.first() == Some(&0) { Key::Tap(n.get(2).copied().unwrap_or(0)) } else { Key::Flick } }
                    _ => continue,
                }
            }
            '\r' | '\n' => Key::Enter,
            '\x1b' | '\x7f' | '\x08' => Key::Back,
            '\x03' => Key::Letter('q'),
            k if k < ' ' => continue,
            k => Key::Letter(k.to_ascii_lowercase()),
        };
        if !*pasted { all.push(key) }
    }
    all
}

// ---- its pages

/// How many pictures a second at most, 0: as many as it can.
const MOST: [u32; 5] = [60, 120, 144, 185, 0];
#[derive(Clone, Copy, PartialEq)] enum Page { Title, Run, Pause, Over { new: bool } }
#[derive(Clone, Copy, PartialEq)] enum Item { Run, GoOn, Again, Fps, Quit }
impl Page {
    fn items(self) -> &'static [Item] { match self { Page::Title => &[Item::Run, Item::Fps, Item::Quit], Page::Run => &[], Page::Pause => &[Item::GoOn, Item::Again, Item::Fps, Item::Quit], Page::Over { .. } => &[Item::Again, Item::Quit] } }
    /// Where the first one is, the others 7 below each other.
    fn top(self, h: i32) -> i32 { (h / 2 - 16).max(3) + match self { Page::Title => 14, Page::Over { .. } => 21, _ => 9 } }
}

fn main() {
    let was = stty("-g");
    if was.is_empty() { eprintln!("start me in a terminal"); return }
    let file = format!("{}/.knight", std::env::var("HOME").unwrap_or_default());
    // the best score, and which of MOST
    let kept: Vec<u32> = fs::read_to_string(&file).unwrap_or_default().split_whitespace().filter_map(|s| s.parse().ok()).collect();
    let (mut best, mut most) = (kept.first().copied().unwrap_or(0), kept.get(1).map_or(0, |m| *m as usize % MOST.len()));
    let keep = |best: u32, most: usize| { let _ = fs::write(&file, format!("{best} {most}")); };
    stty("raw -echo");
    // another screen, no cursor, a finger on the screen comes in as text, and a paste says that it is one
    print!("\x1b[?1049h\x1b[?25l\x1b[?1000h\x1b[?1006h\x1b[?2004h");
    let (tell, typed) = mpsc::channel();
    thread::spawn(move || { let mut b = [0u8; 4096]; while let Ok(n) = std::io::stdin().read(&mut b) { if n == 0 || tell.send(b[..n].to_vec()).is_err() { break } } });

    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos());
    let (mut game, mut page, mut on, mut pasted) = (Game::new(seed), Page::Title, 0, false);
    let (mut before, mut now, mut out, mut line): (Option<Picture>, Picture, String, String) = (None, Picture::new(0, 0), String::new(), String::new());
    let (mut last, mut todo, mut frames, mut second, mut fps) = (Instant::now(), 0.0f32, 0u32, Instant::now(), 0);
    let mut woke = None;
    'game: loop {
        let (cols, rows) = size();
        let (w, h) = (cols.min(160), (rows - 1).min(40) * 2);
        let fits = w >= 40 && h >= 40;
        game.room = w as f32 * 0.5;
        while let Some(b) = woke.take().or_else(|| typed.try_recv().ok()) {
            let b: Vec<u8> = b;
            for k in keys(&b, &mut pasted) {
                let items = page.items();
                let mut chosen = None;
                match (page, k) {
                    (_, Key::Letter('q')) => break 'game,
                    (_, Key::Letter('f')) => chosen = Some(Item::Fps),
                    (Page::Run, k) => match k {
                        Key::Enter | Key::Back | Key::Letter('p') => { page = Page::Pause; on = 0 }
                        Key::Down | Key::Letter('s') => game.dive(),
                        Key::Left(far) => game.go(if far { -24.0 } else { -8.0 }),
                        Key::Right(far) => game.go(if far { 24.0 } else { 8.0 }),
                        Key::Letter('a') => game.go(-8.0),
                        Key::Letter('d') => game.go(8.0),
                        Key::Home => game.go(-999.0),
                        Key::End => game.go(999.0),
                        Key::Up | Key::Tap(_) | Key::Flick | Key::Letter(_) => game.jump(),
                    },
                    // the last taps of the run are not meant for this page
                    (Page::Over { .. }, _) if game.since < 0.6 => {}
                    (_, Key::Up | Key::Letter('w')) => on = (on + items.len() - 1) % items.len(),
                    (_, Key::Down | Key::Letter('s')) => on = (on + 1) % items.len(),
                    (_, Key::Enter | Key::Letter(' ')) => chosen = Some(items[on]),
                    (Page::Pause, Key::Letter('p')) => chosen = Some(Item::GoOn),
                    (Page::Pause | Page::Over { .. }, Key::Back) => { game = Game::new(game.rng.0); page = Page::Title; on = 0 }
                    // beside them all it is the first one
                    (_, Key::Tap(row)) => chosen = Some(items.iter().enumerate().find(|(i, _)| { let y = page.top(h) + *i as i32 * 7; (y - 1..y + 6).contains(&(row * 2 - 1)) }).map_or(items[0], |x| *x.1)),
                    _ => {}
                }
                match chosen {
                    Some(Item::Run | Item::Again) => { game = Game::new(game.rng.0); page = Page::Run }
                    Some(Item::GoOn) => page = Page::Run,
                    Some(Item::Fps) => { most = (most + 1) % MOST.len(); keep(best, most) }
                    Some(Item::Quit) => break 'game,
                    None => {}
                }
            }
        }
        // the keyboard came up over it
        if !fits && page == Page::Run { page = Page::Pause; on = 0 }

        todo += last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        while todo >= STEP {
            todo -= STEP;
            if page == Page::Pause { continue }
            if page == Page::Title { game.clever(); if game.over { game = Game::new(game.rng.0) } }
            game.step();
            if game.over && page == Page::Run {
                let new = game.score() > best;
                if new { best = game.score(); keep(best, most) }
                (page, on) = (Page::Over { new }, 0);
                out.push('\x07');
            }
        }

        if !fits { if before.is_some() || line.is_empty() { line = "small".into(); out.push_str("\x1b[0m\x1b[2J\x1b[Htoo small: close the keyboard or pinch the letters smaller, q ends"); before = None } }
        else {
            if (now.w, now.h) != (w, h) { now = Picture::new(w, h); before = None }
            game.draw(&mut now);
            let (top, big) = ((h / 2 - 16).max(3), if w >= 60 && h >= 50 { 2 } else { 1 });
            // its words stand over the knight
            if page == Page::Pause { for c in &mut now.px { *c = mix(*c, INK, 0.55) } }
            if page != Page::Title { game.board(&mut now) }
            match page {
                Page::Title => now.middle("KNIGHT", top, big, GOLD),
                Page::Run => {}
                Page::Pause => now.middle("PAUSED", top, 1, WHITE),
                Page::Over { new } => {
                    now.middle(if new { "NEW BEST!" } else { "GAME OVER" }, top, 1, if new { GOLD } else { hex(0xFF6B7A) });
                    now.middle(&game.score().to_string(), top + 8, big, WHITE);
                }
            }
            if !matches!(page, Page::Over { .. }) || game.since > 0.6 { for (i, item) in page.items().iter().enumerate() {
                let s = match item { Item::Run => "RUN".into(), Item::GoOn => "GO ON".into(), Item::Again => "AGAIN".into(), Item::Quit => "QUIT".into(), Item::Fps => match MOST[most] { 0 => "FPS NO LIMIT".to_string(), n => format!("FPS {n}") } };
                let y = page.top(h) + i as i32 * 7;
                now.middle(&s, y, 1, if i == on { GOLD } else { WHITE });
                if i == on { now.text(">", (w - s.len() as i32 * 4) / 2 - 6, y, 1, GOLD) }
            } }
            if before.is_none() { out.push_str("\x1b[0m\x1b[2J"); line.clear() }
            changes(&now, before.as_ref(), &mut out);
            let say = if page == Page::Run { format!(" best {best}   {fps} fps   enter: pause   q: end") } else { " tap, space or up: jump   down: dive   left, right: move   enter: choose".into() };
            let say: String = say.chars().take(w as usize - 1).collect();
            if say != line { let _ = write!(out, "\x1b[0m\x1b[{};1H{say}\x1b[K", h / 2 + 1); line = say }
            // the one before is the next one's paper
            match &mut before { Some(b) => std::mem::swap(b, &mut now), None => before = Some(std::mem::replace(&mut now, Picture::new(w, h))) }
        }
        if !out.is_empty() {
            let mut o = std::io::stdout().lock();
            if o.write_all(out.as_bytes()).and_then(|_| o.flush()).is_err() { break }
            out.clear();
        }
        frames += 1;
        if second.elapsed().as_secs() >= 1 { (fps, frames, second) = (frames, 0, Instant::now()) }
        // a key does not wait for the next picture, it makes one
        // and no limit only counts while he runs: left open on a page it would only make the phone hot
        let rest = match (MOST[most], page) { _ if !fits || page == Page::Pause => Duration::from_millis(50), (0, Page::Run) => Duration::ZERO, (0, _) => Duration::from_secs(1) / 120, (n, _) => Duration::from_secs(1) / n };
        if rest > last.elapsed() { woke = typed.recv_timeout(rest - last.elapsed()).ok() }
    }
    print!("\x1b[?2004l\x1b[?1006l\x1b[?1000l\x1b[?25h\x1b[0m\x1b[?1049l");
    let _ = std::io::stdout().flush();
    stty(&was);
    println!("best {best}");
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Whoever jumps in time can always go on, however fast it got.
    #[test] fn one_can_always_go_on() {
        let (mut slain, mut chests) = (0, 0);
        for seed in 1..200 {
            let mut g = Game::new(seed * 7919);
            for _ in 0..240 * 100 {
                g.shield = false;
                g.clever();
                g.step();
                chests += (g.said.1 > 1.599) as u32;
                assert!(!g.over, "seed {seed}, after {} pixels at {} a second", g.gone, g.speed());
            }
            assert!(g.got > 0 && g.speed() == 95.0);
            slain += g.slain;
        }
        println!("{chests} chests, {slain} slimes jumped flat");
    }
    fn with(kind: Kind, y: f32, vy: f32) -> Game { let mut g = Game::new(5); g.things.push_back(Thing { x: 9.0, kind, look: 0 }); (g.next, g.y, g.vy) = (1e9, y, vy); g }
    #[test] fn what_a_touch_does() {
        let mut g = with(Kind::Slime, 0.0, 0.0); g.step(); assert!(g.over);
        let mut g = with(Kind::Slime, 8.0, -20.0); g.step(); assert!(!g.over && g.slain == 1 && g.vy > 0.0 && g.things.is_empty());
        let mut g = with(Kind::Slime, 0.0, 0.0); g.shield = true; g.step(); assert!(!g.over && !g.shield && g.things.is_empty());
        let mut g = with(Kind::Bat, 0.0, 0.0); g.step(); assert!(!g.over);
        let mut g = with(Kind::Bat, 12.0, 0.0); g.step(); assert!(g.over);
        let mut g = with(Kind::Chest, 0.0, 0.0); g.step(); assert!(!g.over && g.things.is_empty() && (g.shield || g.magnet > 0.0 || g.wings > 0.0));
    }
    #[test] fn wings_jump_once_more() {
        let mut g = Game::new(5); (g.next, g.wings) = (1e9, 9.0);
        let mut ups = 0;
        for _ in 0..240 { let v = g.vy; g.jump(); g.step(); ups += (g.vy > v + 20.0) as u32; if g.y == 0.0 && ups > 0 { break } }
        assert_eq!(ups, 2);
    }
    #[test] fn dives_and_moves() {
        let mut g = Game::new(5); g.next = 1e9;
        g.dive(); g.step(); assert!(g.y == 0.0);
        g.jump(); for _ in 0..60 { g.step() }
        let high = g.y; g.dive(); for _ in 0..30 { g.step() } assert!(high > 10.0 && g.y == 0.0);
        g.room = 40.0; g.go(999.0);
        for _ in 0..240 { let me = g.gone + g.at; g.step(); assert!(g.gone + g.at > me) } assert!((g.at - 40.0).abs() < 0.01);
        g.go(-999.0); for _ in 0..240 { let me = g.gone + g.at; g.step(); assert!(g.gone + g.at > me) } assert!((g.at - 2.0).abs() < 0.01);
    }
    #[test] fn what_is_typed() {
        let mut p = false;
        let mut k = |s: &str| keys(s.as_bytes(), &mut p);
        assert_eq!(k("\x1b[A\x1bOB\x1b[C\x1b[1;5D\x1b[1;2C"), [Key::Up, Key::Down, Key::Right(false), Key::Left(true), Key::Right(false)]);
        assert_eq!(k("\x1b[H\x1b[F\r\x7f\x1b"), [Key::Home, Key::End, Key::Enter, Key::Back, Key::Back]);
        assert_eq!(k("\x1b[<0;10;12M\x1b[<0;10;12m\x1b[<65;1;1M P"), [Key::Tap(12), Key::Flick, Key::Letter(' '), Key::Letter('p')]);
        // Select all in NextBoard empties the line before the next key, F1 and the like are nothing here, and a pasted q does not end it
        assert_eq!(k("\x05\x15\x15\x15\x1b[A\x1bOP\x1b[15~"), [Key::Up]);
        assert_eq!(k("\x1b[200~quit"), []);
        assert_eq!(k("q\x1b[201~ف"), [Key::Letter('ف')]);
    }
    /// Drawn twice, nothing is written; and pictures to look at: KNIGHT_PPM=<folder>.
    #[test] fn only_changes_are_written() {
        let (mut g, mut p, mut o) = (Game::new(3), Picture::new(80, 56), String::new());
        g.draw(&mut p);
        changes(&p, None, &mut o);
        let (whole, mut sum) = (o.len(), 0);
        for n in 0..240 * 60 {
            g.clever();
            g.step();
            if n % 4 != 0 { continue }
            let mut q = Picture::new(80, 56);
            g.draw(&mut q);
            g.board(&mut q);
            o.clear(); changes(&q, Some(&p), &mut o); sum += o.len();
            if let (Ok(d), true) = (std::env::var("KNIGHT_PPM"), n % 240 == 0) { let mut f = b"P6 80 56 255\n".to_vec(); f.extend(q.px.iter().flatten()); fs::write(format!("{d}/{:03}.ppm", n / 240), f).unwrap() }
            p = q;
            o.clear(); changes(&p, Some(&p), &mut o); assert!(o.is_empty());
        }
        println!("a whole picture {whole} bytes, a change {} on average", sum / 3600);
        assert!(sum / 3600 < whole / 2);
    }
}
