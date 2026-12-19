//! Clipper 6.4.2 — port Rust dari versi JavaScript (`clipper.js` 6.4.2.2, port JS oleh Timo) yang dipakai
//! Pit Studio HTML. Pustaka asli © Angus Johnson 2010-2017, lisensi Boost Software License 1.0
//! (<http://www.boost.org/LICENSE_1_0.txt>); bagian Int128 di JS memakai JSBN © Tom Wu 2005 (lisensi BSD).
//!
//! Tujuan port ini: keluaran **identik bit-demi-bit** dengan clipper.js di V8 (Node/Chrome), termasuk
//! urutan path, titik awal path, dan setiap koordinat. Karena itu:
//! * koordinat internal disimpan sebagai `f64` (sama dengan `Number` JS, termasuk −0) dan setiap ekspresi
//!   aritmetika ditulis dengan urutan operasi yang sama seperti JS;
//! * pembulatan memakai `Clipper.Round` versi V8 (`a < 0 ? ceil(a − 0.5) : floor(a + 0.5)`),
//!   `Cast_Int64` = pemotongan ke arah nol, `Cast_Int32` = `~~x` (ToInt32);
//! * jalur "full range" (koordinat > 47453132) meniru Int128 JS yang sebenarnya adalah JSBN dengan digit
//!   28-bit (`am3`) — termasuk perilakunya yang keliru untuk nilai > 2^28 (lihat modul [`jsbn`]);
//! * trigonometri memakai crate `libm` (fdlibm, sama dengan V8) agar hasil sama di semua platform.
//!
//! Yang didukung: `Clipper` (jalur tertutup; jalur terbuka hanya di struktur internal, tanpa PolyTree),
//! `SimplifyPolygon(s)`, `CleanPolygon(s)`, `ClipperOffset` (semua JoinType/EndType, keluaran Paths),
//! `Area`, `Orientation`, `PointInPolygon`, dan `ClipperLib.JS.Lighten`.

// Konstanta π versi JS (3.14159265358979, 6.28318530717959) dan struktur cabang JS ditiru apa adanya.
#![allow(clippy::approx_constant, clippy::if_same_then_else, clippy::manual_clamp)]

use std::panic::{AssertUnwindSafe, catch_unwind};

/// Titik bilangan bulat (satuan klien, mis. meter × 100).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IntPoint {
    pub x: i64,
    pub y: i64,
}

impl IntPoint {
    pub const fn new(x: i64, y: i64) -> Self {
        IntPoint { x, y }
    }
}

pub type Path = Vec<IntPoint>;
pub type Paths = Vec<Path>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipType {
    Intersection,
    Union,
    Difference,
    Xor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolyType {
    Subject,
    Clip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolyFillType {
    EvenOdd,
    NonZero,
    Positive,
    Negative,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinType {
    Square,
    Round,
    Miter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndType {
    ClosedPolygon,
    ClosedLine,
    OpenButt,
    OpenSquare,
    OpenRound,
}

/// Galat yang di JS berupa eksepsi (`ClipperLib.Error` melempar ReferenceError `alert` di Node,
/// atau TypeError/ReferenceError lain dari kode JS).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipperError(pub String);

impl std::fmt::Display for ClipperError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "clipper: {}", self.0)
    }
}

impl std::error::Error for ClipperError {}

type Hasil<T> = Result<T, ClipperError>;

fn galat<T>(m: &str) -> Hasil<T> {
    Err(ClipperError(m.to_string()))
}

// ---------------------------------------------------------------------------------------------
// Primitif numerik ala JS
// ---------------------------------------------------------------------------------------------

/// Titik internal: koordinat `Number` JS.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct P {
    x: f64,
    y: f64,
}

const fn p(x: f64, y: f64) -> P {
    P { x, y }
}

fn ke_p(a: &IntPoint) -> P {
    p(a.x as f64, a.y as f64)
}

fn ke_int(a: &P) -> IntPoint {
    IntPoint { x: a.x as i64, y: a.y as i64 }
}

/// `ClipperLib.Clipper.Round` di V8 (varian R2).
#[inline]
fn round(a: f64) -> f64 {
    if a < 0.0 { (a - 0.5).ceil() } else { (a + 0.5).floor() }
}

/// ToInt32 ECMAScript (`x | 0`, `~~x`).
#[inline]
fn to_i32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc() % 4294967296.0;
    (t as i64) as i32
}

/// `ClipperLib.Cast_Int64` versi Chrome/Node.
#[inline]
fn cast_i64(a: f64) -> f64 {
    if !(-2147483648.0..=2147483647.0).contains(&a) { if a < 0.0 { a.ceil() } else { a.floor() } } else { to_i32(a) as f64 }
}

/// Peniru Int128 clipper.js = BigInteger JSBN (Tom Wu) dengan `am3`, 28 bit per digit (pilihan V8).
/// `fromInt` JSBN hanya benar untuk |x| < 2^28; clipper.js memakainya untuk selisih koordinat sebesar
/// apa pun, sehingga digit "kegemukan" dan operasi bit 32-bit menghasilkan produk yang salah tetapi
/// deterministik. Perilaku itu ditiru apa adanya.
mod jsbn {
    use super::to_i32;
    const DB: i32 = 28;
    const DM: i32 = (1 << DB) - 1;
    const DV: f64 = (1i64 << DB) as f64;

    /// Digit maksimum yang mungkin muncul (fromInt ≤ 1 digit, abs ≤ 2, produk ≤ 4, negasi ≤ 5).
    const N: usize = 8;

    #[derive(Clone, Copy, Debug)]
    pub(super) struct Bn {
        t: usize,
        s: f64,
        d: [f64; N],
    }

    impl Bn {
        fn set(&mut self, i: usize, v: f64) {
            self.d[i] = v;
        }
        fn clamp(&mut self) {
            let c = (to_i32(self.s) & DM) as f64;
            while self.t > 0 && self.d[self.t - 1] == c {
                self.t -= 1;
            }
        }
    }

    pub(super) fn from_int(x: f64) -> Bn {
        let mut b = Bn { t: 1, s: if x < 0.0 { -1.0 } else { 0.0 }, d: [0.0; N] };
        if x > 0.0 {
            b.d[0] = x;
        } else if x < -1.0 {
            b.d[0] = x + DV;
        } else {
            b.t = 0;
        }
        b
    }

    /// `BigInteger.ZERO.subTo(a, r)`.
    fn nol_kurang(a: &Bn) -> Bn {
        let mut r = Bn { t: 0, s: 0.0, d: [0.0; N] };
        let mut c = 0.0f64;
        let mut i = 0;
        // m = min(a.t, 0) = 0; a.t < 0 tidak mungkin → cabang else
        c += 0.0;
        while i < a.t {
            c -= a.d[i];
            r.set(i, (to_i32(c) & DM) as f64);
            c = (to_i32(c) >> DB) as f64;
            i += 1;
        }
        c -= a.s;
        r.s = if c < 0.0 { -1.0 } else { 0.0 };
        if c < -1.0 {
            r.set(i, DV + c);
            i += 1;
        } else if c > 0.0 {
            r.set(i, c);
            i += 1;
        }
        r.t = i;
        r.clamp();
        r
    }

    fn abs(b: &Bn) -> Bn {
        if b.s < 0.0 { nol_kurang(b) } else { *b }
    }

    #[allow(clippy::too_many_arguments)]
    fn am3(this: &[f64], mut i: usize, x: f64, w: &mut [f64], mut j: usize, mut c: f64, mut n: i64) -> f64 {
        let xi = to_i32(x);
        let xl = (xi & 0x3fff) as f64;
        let xh = (xi >> 14) as f64;
        loop {
            n -= 1;
            if n < 0 {
                break;
            }
            let ti = to_i32(this[i]);
            let l0 = (ti & 0x3fff) as f64;
            let h = (ti >> 14) as f64;
            i += 1;
            let m = xh * l0 + h * xl;
            let l = xl * l0 + (((to_i32(m) & 0x3fff) << 14) as f64) + w[j] + c;
            c = (((to_i32(l) >> 28) as f64) + ((to_i32(m) >> 14) as f64)) + xh * h;
            w[j] = (to_i32(l) & 0xfffffff) as f64;
            j += 1;
        }
        c
    }

    pub(super) fn mul(a: &Bn, b: &Bn) -> Bn {
        let x = abs(a);
        let y = abs(b);
        let n = x.t + y.t;
        let mut r = Bn { t: n, s: 0.0, d: [0.0; N] };
        for i in 0..y.t {
            let c = am3(&x.d, 0, y.d[i], &mut r.d, i, 0.0, x.t as i64);
            r.d[i + x.t] = c;
        }
        r.s = 0.0;
        r.clamp();
        if a.s != b.s { nol_kurang(&r) } else { r }
    }

    pub(super) fn sama(a: &Bn, b: &Bn) -> bool {
        a.s == b.s && a.t == b.t && (0..a.t).all(|i| a.d[i] == b.d[i])
    }

    /// `Int128.op_Equality(Int128Mul(a, b), Int128Mul(c, d))`.
    pub(super) fn kali_sama(a: f64, b: f64, c: f64, d: f64) -> bool {
        sama(&mul(&from_int(a), &from_int(b)), &mul(&from_int(c), &from_int(d)))
    }
}

/// SlopesEqual(pt1, pt2, pt3) (varian 4 argumen JS).
#[inline]
fn slopes_eq3(p1: P, p2: P, p3: P, full: bool) -> bool {
    if full {
        jsbn::kali_sama(p1.y - p2.y, p2.x - p3.x, p1.x - p2.x, p2.y - p3.y)
    } else {
        cast_i64((p1.y - p2.y) * (p2.x - p3.x)) - cast_i64((p1.x - p2.x) * (p2.y - p3.y)) == 0.0
    }
}

/// SlopesEqual(pt1, pt2, pt3, pt4) (varian 5 argumen JS).
#[inline]
fn slopes_eq4(p1: P, p2: P, p3: P, p4: P, full: bool) -> bool {
    if full {
        jsbn::kali_sama(p1.y - p2.y, p3.x - p4.x, p1.x - p2.x, p3.y - p4.y)
    } else {
        cast_i64((p1.y - p2.y) * (p3.x - p4.x)) - cast_i64((p1.x - p2.x) * (p3.y - p4.y)) == 0.0
    }
}

// ---------------------------------------------------------------------------------------------
// Struktur internal (arena + indeks; NIL = null JS)
// ---------------------------------------------------------------------------------------------

const NIL: usize = usize::MAX;
const HORIZONTAL: f64 = -9007199254740992.0;
const SKIP: i32 = -2;
const UNASSIGNED: i32 = -1;
const LO_RANGE: f64 = 47453132.0;
const HI_RANGE: f64 = 4503599627370495.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    RightToLeft,
    LeftToRight,
}

#[derive(Clone, Debug)]
struct Edge {
    bot: P,
    curr: P,
    top: P,
    delta: P,
    dx: f64,
    poly_typ: PolyType,
    side: Side,
    wind_delta: i32,
    wind_cnt: i32,
    wind_cnt2: i32,
    out_idx: i32,
    next: usize,
    prev: usize,
    next_in_lml: usize,
    next_in_ael: usize,
    prev_in_ael: usize,
    next_in_sel: usize,
    prev_in_sel: usize,
}

impl Default for Edge {
    fn default() -> Self {
        Edge {
            bot: P::default(),
            curr: P::default(),
            top: P::default(),
            delta: P::default(),
            dx: 0.0,
            poly_typ: PolyType::Subject,
            side: Side::Left,
            wind_delta: 0,
            wind_cnt: 0,
            wind_cnt2: 0,
            out_idx: 0,
            next: NIL,
            prev: NIL,
            next_in_lml: NIL,
            next_in_ael: NIL,
            prev_in_ael: NIL,
            next_in_sel: NIL,
            prev_in_sel: NIL,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct LocMin {
    y: f64,
    left: usize,
    right: usize,
    next: usize,
}

#[derive(Clone, Copy, Debug)]
struct OutRec {
    idx: usize,
    is_hole: bool,
    is_open: bool,
    first_left: usize,
    pts: usize,
    bottom_pt: usize,
}

#[derive(Clone, Copy, Debug)]
struct OutPt {
    idx: usize,
    pt: P,
    next: usize,
    prev: usize,
}

#[derive(Clone, Copy, Debug)]
struct Join {
    op1: usize,
    op2: usize,
    off: P,
}

#[derive(Clone, Copy, Debug)]
struct INode {
    e1: usize,
    e2: usize,
    pt: P,
}

fn horz_segments_overlap(mut a1: f64, mut a2: f64, mut b1: f64, mut b2: f64) -> bool {
    if a1 > a2 {
        std::mem::swap(&mut a1, &mut a2);
    }
    if b1 > b2 {
        std::mem::swap(&mut b1, &mut b2);
    }
    (a1 < b2) && (b1 < a2)
}

fn get_dx(p1: P, p2: P) -> f64 {
    if p1.y == p2.y { HORIZONTAL } else { (p2.x - p1.x) / (p2.y - p1.y) }
}

fn pt2_is_between(p1: P, p2: P, p3: P) -> bool {
    if p1 == p3 || p1 == p2 || p3 == p2 {
        false
    } else if p1.x != p3.x {
        (p2.x > p1.x) == (p2.x < p3.x)
    } else {
        (p2.y > p1.y) == (p2.y < p3.y)
    }
}

/// Mesin Clipper (ClipperBase + Clipper JS).
struct Mesin {
    ed: Vec<Edge>,
    minima: Vec<LocMin>,
    minima_head: usize,
    current_lm: usize,
    use_full_range: bool,
    has_open_paths: bool,
    preserve_collinear: bool,
    reverse_solution: bool,
    strictly_simple: bool,
    /// Scanbeam: himpunan Y unik, terurut naik (pop = maksimum), setara linked-list menurun di JS.
    scanbeam: Vec<f64>,
    /// Daftar maxima (StrictlySimple): unik, terurut naik.
    maxima: Vec<f64>,
    polyouts: Vec<OutRec>,
    op: Vec<OutPt>,
    active: usize,
    sorted: usize,
    ilist: Vec<INode>,
    clip_type: ClipType,
    subj_fill: PolyFillType,
    clip_fill: PolyFillType,
    joins: Vec<Join>,
    ghost_joins: Vec<Join>,
}

impl Mesin {
    fn new() -> Self {
        Mesin {
            ed: Vec::new(),
            minima: Vec::new(),
            minima_head: NIL,
            current_lm: NIL,
            use_full_range: false,
            has_open_paths: false,
            preserve_collinear: false,
            reverse_solution: false,
            strictly_simple: false,
            scanbeam: Vec::new(),
            maxima: Vec::new(),
            polyouts: Vec::new(),
            op: Vec::new(),
            active: NIL,
            sorted: NIL,
            ilist: Vec::new(),
            clip_type: ClipType::Intersection,
            subj_fill: PolyFillType::EvenOdd,
            clip_fill: PolyFillType::EvenOdd,
            joins: Vec::new(),
            ghost_joins: Vec::new(),
        }
    }

    #[inline]
    fn is_horizontal(&self, e: usize) -> bool {
        self.ed[e].delta.y == 0.0
    }

    #[inline]
    fn top_x(&self, e: usize, cy: f64) -> f64 {
        let ed = &self.ed[e];
        if cy == ed.top.y {
            return ed.top.x;
        }
        ed.bot.x + round(ed.dx * (cy - ed.bot.y))
    }

    fn slopes_eq_e(&self, e1: usize, e2: usize) -> bool {
        let (a, b) = (&self.ed[e1], &self.ed[e2]);
        if self.use_full_range {
            jsbn::kali_sama(a.delta.y, b.delta.x, a.delta.x, b.delta.y)
        } else {
            cast_i64(a.delta.y * b.delta.x) == cast_i64(a.delta.x * b.delta.y)
        }
    }

    // ----------------------------------------------------------------- ClipperBase

    fn range_test(&mut self, pt: P) -> Hasil<()> {
        if self.use_full_range {
            if pt.x > HI_RANGE || pt.y > HI_RANGE || -pt.x > HI_RANGE || -pt.y > HI_RANGE {
                return galat("Coordinate outside allowed range in RangeTest().");
            }
        } else if pt.x > LO_RANGE || pt.y > LO_RANGE || -pt.x > LO_RANGE || -pt.y > LO_RANGE {
            self.use_full_range = true;
            return self.range_test(pt);
        }
        Ok(())
    }

    fn init_edge(&mut self, e: usize, next: usize, prev: usize, pt: P) {
        let ed = &mut self.ed[e];
        ed.next = next;
        ed.prev = prev;
        ed.curr = pt;
        ed.out_idx = -1;
    }

    fn init_edge2(&mut self, e: usize, pt: PolyType) {
        let nc = self.ed[self.ed[e].next].curr;
        let ed = &mut self.ed[e];
        if ed.curr.y >= nc.y {
            ed.bot = ed.curr;
            ed.top = nc;
        } else {
            ed.top = ed.curr;
            ed.bot = nc;
        }
        self.set_dx(e);
        self.ed[e].poly_typ = pt;
    }

    fn set_dx(&mut self, e: usize) {
        let ed = &mut self.ed[e];
        ed.delta.x = ed.top.x - ed.bot.x;
        ed.delta.y = ed.top.y - ed.bot.y;
        if ed.delta.y == 0.0 {
            ed.dx = HORIZONTAL;
        } else {
            ed.dx = ed.delta.x / ed.delta.y;
        }
    }

    fn find_next_loc_min(&self, mut e: usize) -> usize {
        let ed = &self.ed;
        loop {
            while ed[e].bot != ed[ed[e].prev].bot || ed[e].curr == ed[e].top {
                e = ed[e].next;
            }
            if ed[e].dx != HORIZONTAL && ed[ed[e].prev].dx != HORIZONTAL {
                break;
            }
            while ed[ed[e].prev].dx == HORIZONTAL {
                e = ed[e].prev;
            }
            let e2 = e;
            while ed[e].dx == HORIZONTAL {
                e = ed[e].next;
            }
            if ed[e].top.y == ed[ed[e].prev].bot.y {
                continue;
            }
            if ed[ed[e2].prev].bot.x < ed[e].bot.x {
                e = e2;
            }
            break;
        }
        e
    }

    fn reverse_horizontal(&mut self, e: usize) {
        let ed = &mut self.ed[e];
        std::mem::swap(&mut ed.top.x, &mut ed.bot.x);
    }

    fn process_bound(&mut self, e0: usize, lbif: bool) -> usize {
        let mut e = e0;
        let mut result = e;
        if self.ed[result].out_idx == SKIP {
            e = result;
            if lbif {
                while self.ed[e].top.y == self.ed[self.ed[e].next].bot.y {
                    e = self.ed[e].next;
                }
                while e != result && self.ed[e].dx == HORIZONTAL {
                    e = self.ed[e].prev;
                }
            } else {
                while self.ed[e].top.y == self.ed[self.ed[e].prev].bot.y {
                    e = self.ed[e].prev;
                }
                while e != result && self.ed[e].dx == HORIZONTAL {
                    e = self.ed[e].next;
                }
            }
            if e == result {
                result = if lbif { self.ed[e].next } else { self.ed[e].prev };
            } else {
                e = if lbif { self.ed[result].next } else { self.ed[result].prev };
                let lm = LocMin { y: self.ed[e].bot.y, left: NIL, right: e, next: NIL };
                self.ed[e].wind_delta = 0;
                result = self.process_bound(e, lbif);
                self.insert_local_minima(lm);
            }
            return result;
        }
        if self.ed[e].dx == HORIZONTAL {
            let es = if lbif { self.ed[e].prev } else { self.ed[e].next };
            if self.ed[es].dx == HORIZONTAL {
                if self.ed[es].bot.x != self.ed[e].bot.x && self.ed[es].top.x != self.ed[e].bot.x {
                    self.reverse_horizontal(e);
                }
            } else if self.ed[es].bot.x != self.ed[e].bot.x {
                self.reverse_horizontal(e);
            }
        }
        let e_start = e;
        if lbif {
            while self.ed[result].top.y == self.ed[self.ed[result].next].bot.y && self.ed[self.ed[result].next].out_idx != SKIP {
                result = self.ed[result].next;
            }
            if self.ed[result].dx == HORIZONTAL && self.ed[self.ed[result].next].out_idx != SKIP {
                let mut horz = result;
                while self.ed[self.ed[horz].prev].dx == HORIZONTAL {
                    horz = self.ed[horz].prev;
                }
                if self.ed[self.ed[horz].prev].top.x > self.ed[self.ed[result].next].top.x {
                    result = self.ed[horz].prev;
                }
            }
            while e != result {
                self.ed[e].next_in_lml = self.ed[e].next;
                if self.ed[e].dx == HORIZONTAL && e != e_start && self.ed[e].bot.x != self.ed[self.ed[e].prev].top.x {
                    self.reverse_horizontal(e);
                }
                e = self.ed[e].next;
            }
            if self.ed[e].dx == HORIZONTAL && e != e_start && self.ed[e].bot.x != self.ed[self.ed[e].prev].top.x {
                self.reverse_horizontal(e);
            }
            result = self.ed[result].next;
        } else {
            while self.ed[result].top.y == self.ed[self.ed[result].prev].bot.y && self.ed[self.ed[result].prev].out_idx != SKIP {
                result = self.ed[result].prev;
            }
            if self.ed[result].dx == HORIZONTAL && self.ed[self.ed[result].prev].out_idx != SKIP {
                let mut horz = result;
                while self.ed[self.ed[horz].next].dx == HORIZONTAL {
                    horz = self.ed[horz].next;
                }
                let a = self.ed[self.ed[horz].next].top.x;
                let b = self.ed[self.ed[result].prev].top.x;
                if a >= b {
                    result = self.ed[horz].next;
                }
            }
            while e != result {
                self.ed[e].next_in_lml = self.ed[e].prev;
                if self.ed[e].dx == HORIZONTAL && e != e_start && self.ed[e].bot.x != self.ed[self.ed[e].next].top.x {
                    self.reverse_horizontal(e);
                }
                e = self.ed[e].prev;
            }
            if self.ed[e].dx == HORIZONTAL && e != e_start && self.ed[e].bot.x != self.ed[self.ed[e].next].top.x {
                self.reverse_horizontal(e);
            }
            result = self.ed[result].prev;
        }
        result
    }

    fn remove_edge(&mut self, e: usize) -> usize {
        let (pv, nx) = (self.ed[e].prev, self.ed[e].next);
        self.ed[pv].next = nx;
        self.ed[nx].prev = pv;
        self.ed[e].prev = NIL;
        nx
    }

    fn add_path(&mut self, pg: &[P], poly_typ: PolyType, closed: bool) -> Hasil<bool> {
        if !closed && poly_typ == PolyType::Clip {
            return galat("AddPath: Open paths must be subject.");
        }
        let mut high_i = pg.len() as isize - 1;
        if closed {
            while high_i > 0 && pg[high_i as usize] == pg[0] {
                high_i -= 1;
            }
        }
        while high_i > 0 && pg[high_i as usize] == pg[high_i as usize - 1] {
            high_i -= 1;
        }
        if (closed && high_i < 2) || (!closed && high_i < 1) {
            return Ok(false);
        }
        let hi = high_i as usize;
        let base = self.ed.len();
        self.ed.resize(base + hi + 1, Edge::default());
        self.range_test(pg[0])?;
        self.range_test(pg[hi])?;
        self.init_edge(base, base + 1, base + hi, pg[0]);
        self.init_edge(base + hi, base, base + hi - 1, pg[hi]);
        for i in (1..hi).rev() {
            self.range_test(pg[i])?;
            self.init_edge(base + i, base + i + 1, base + i - 1, pg[i]);
        }
        let mut e_start = base;
        let mut e = e_start;
        let mut e_loop_stop = e_start;
        loop {
            // JS: `E.Curr === E.Next.Curr` membandingkan referensi objek → hanya benar bila E === E.Next.
            if e == self.ed[e].next && (closed || self.ed[e].next != e_start) {
                break;
            }
            if self.ed[e].prev == self.ed[e].next {
                break;
            } else if closed
                && slopes_eq3(self.ed[self.ed[e].prev].curr, self.ed[e].curr, self.ed[self.ed[e].next].curr, self.use_full_range)
                && (!self.preserve_collinear || !pt2_is_between(self.ed[self.ed[e].prev].curr, self.ed[e].curr, self.ed[self.ed[e].next].curr))
            {
                if e == e_start {
                    e_start = self.ed[e].next;
                }
                e = self.remove_edge(e);
                e = self.ed[e].prev;
                e_loop_stop = e;
                continue;
            }
            e = self.ed[e].next;
            if e == e_loop_stop || (!closed && self.ed[e].next == e_start) {
                break;
            }
        }
        if (!closed && e == self.ed[e].next) || (closed && self.ed[e].prev == self.ed[e].next) {
            return Ok(false);
        }
        if !closed {
            self.has_open_paths = true;
            let pv = self.ed[e_start].prev;
            self.ed[pv].out_idx = SKIP;
        }
        let mut is_flat = true;
        e = e_start;
        loop {
            self.init_edge2(e, poly_typ);
            e = self.ed[e].next;
            if is_flat && self.ed[e].curr.y != self.ed[e_start].curr.y {
                is_flat = false;
            }
            if e == e_start {
                break;
            }
        }
        if is_flat {
            if closed {
                return Ok(false);
            }
            let pv = self.ed[e].prev;
            self.ed[pv].out_idx = SKIP;
            let lm = LocMin { y: self.ed[e].bot.y, left: NIL, right: e, next: NIL };
            self.ed[e].side = Side::Right;
            self.ed[e].wind_delta = 0;
            loop {
                if self.ed[e].bot.x != self.ed[self.ed[e].prev].top.x {
                    self.reverse_horizontal(e);
                }
                if self.ed[self.ed[e].next].out_idx == SKIP {
                    break;
                }
                self.ed[e].next_in_lml = self.ed[e].next;
                e = self.ed[e].next;
            }
            self.insert_local_minima(lm);
            return Ok(true);
        }
        let mut e_min = NIL;
        let pv = self.ed[e].prev;
        if self.ed[pv].bot == self.ed[pv].top {
            e = self.ed[e].next;
        }
        loop {
            e = self.find_next_loc_min(e);
            if e == e_min {
                break;
            } else if e_min == NIL {
                e_min = e;
            }
            let mut lm = LocMin { y: self.ed[e].bot.y, left: NIL, right: NIL, next: NIL };
            let lbif;
            if self.ed[e].dx < self.ed[self.ed[e].prev].dx {
                lm.left = self.ed[e].prev;
                lm.right = e;
                lbif = false;
            } else {
                lm.left = e;
                lm.right = self.ed[e].prev;
                lbif = true;
            }
            self.ed[lm.left].side = Side::Left;
            self.ed[lm.right].side = Side::Right;
            if !closed {
                self.ed[lm.left].wind_delta = 0;
            } else if self.ed[lm.left].next == lm.right {
                self.ed[lm.left].wind_delta = -1;
            } else {
                self.ed[lm.left].wind_delta = 1;
            }
            self.ed[lm.right].wind_delta = -self.ed[lm.left].wind_delta;
            e = self.process_bound(lm.left, lbif);
            if self.ed[e].out_idx == SKIP {
                e = self.process_bound(e, lbif);
            }
            let mut e2 = self.process_bound(lm.right, !lbif);
            if self.ed[e2].out_idx == SKIP {
                e2 = self.process_bound(e2, !lbif);
            }
            if self.ed[lm.left].out_idx == SKIP {
                lm.left = NIL;
            } else if self.ed[lm.right].out_idx == SKIP {
                lm.right = NIL;
            }
            self.insert_local_minima(lm);
            if !lbif {
                e = e2;
            }
        }
        Ok(true)
    }

    fn add_paths(&mut self, ppg: &[Vec<P>], poly_typ: PolyType, closed: bool) -> Hasil<bool> {
        let mut r = false;
        for pg in ppg {
            if self.add_path(pg, poly_typ, closed)? {
                r = true;
            }
        }
        Ok(r)
    }

    fn insert_local_minima(&mut self, mut lm: LocMin) {
        let id = self.minima.len();
        if self.minima_head == NIL {
            self.minima.push(lm);
            self.minima_head = id;
        } else if lm.y >= self.minima[self.minima_head].y {
            lm.next = self.minima_head;
            self.minima.push(lm);
            self.minima_head = id;
        } else {
            let mut t = self.minima_head;
            while self.minima[t].next != NIL && lm.y < self.minima[self.minima[t].next].y {
                t = self.minima[t].next;
            }
            lm.next = self.minima[t].next;
            self.minima.push(lm);
            self.minima[t].next = id;
        }
    }

    fn pop_local_minima(&mut self, y: f64) -> Option<usize> {
        let c = self.current_lm;
        if c != NIL && self.minima[c].y == y {
            self.current_lm = self.minima[c].next;
            return Some(c);
        }
        None
    }

    fn reset(&mut self) {
        self.current_lm = self.minima_head;
        if self.current_lm == NIL {
            return;
        }
        self.scanbeam.clear();
        let mut lm = self.minima_head;
        while lm != NIL {
            let m = self.minima[lm];
            self.insert_scanbeam(m.y);
            for e in [m.left, m.right] {
                if e != NIL {
                    self.ed[e].curr = self.ed[e].bot;
                    self.ed[e].out_idx = UNASSIGNED;
                }
            }
            lm = m.next;
        }
        self.active = NIL;
    }

    fn insert_scanbeam(&mut self, y: f64) {
        match self.scanbeam.binary_search_by(|v| v.partial_cmp(&y).unwrap()) {
            Ok(_) => {}
            Err(i) => self.scanbeam.insert(i, y),
        }
    }

    /// PopScanbeam JS: bila kosong mengembalikan (false, 0).
    fn pop_scanbeam(&mut self) -> (bool, f64) {
        match self.scanbeam.pop() {
            Some(y) => (true, y),
            None => (false, 0.0),
        }
    }

    fn create_out_rec(&mut self) -> usize {
        let i = self.polyouts.len();
        self.polyouts.push(OutRec { idx: i, is_hole: false, is_open: false, first_left: NIL, pts: NIL, bottom_pt: NIL });
        i
    }

    fn new_op(&mut self, idx: usize, pt: P) -> usize {
        let i = self.op.len();
        self.op.push(OutPt { idx, pt, next: i, prev: i });
        i
    }

    fn update_edge_into_ael(&mut self, e: usize) -> Hasil<usize> {
        let nl = self.ed[e].next_in_lml;
        if nl == NIL {
            return galat("UpdateEdgeIntoAEL: invalid call");
        }
        let ap = self.ed[e].prev_in_ael;
        let an = self.ed[e].next_in_ael;
        self.ed[nl].out_idx = self.ed[e].out_idx;
        if ap != NIL {
            self.ed[ap].next_in_ael = nl;
        } else {
            self.active = nl;
        }
        if an != NIL {
            self.ed[an].prev_in_ael = nl;
        }
        let (side, wd, wc, wc2) = (self.ed[e].side, self.ed[e].wind_delta, self.ed[e].wind_cnt, self.ed[e].wind_cnt2);
        let n = &mut self.ed[nl];
        n.side = side;
        n.wind_delta = wd;
        n.wind_cnt = wc;
        n.wind_cnt2 = wc2;
        n.curr = n.bot;
        n.prev_in_ael = ap;
        n.next_in_ael = an;
        if !self.is_horizontal(nl) {
            let ty = self.ed[nl].top.y;
            self.insert_scanbeam(ty);
        }
        Ok(nl)
    }

    fn swap_positions_in_ael(&mut self, e1: usize, e2: usize) {
        if self.ed[e1].next_in_ael == self.ed[e1].prev_in_ael || self.ed[e2].next_in_ael == self.ed[e2].prev_in_ael {
            return;
        }
        if self.ed[e1].next_in_ael == e2 {
            let next = self.ed[e2].next_in_ael;
            if next != NIL {
                self.ed[next].prev_in_ael = e1;
            }
            let prev = self.ed[e1].prev_in_ael;
            if prev != NIL {
                self.ed[prev].next_in_ael = e2;
            }
            self.ed[e2].prev_in_ael = prev;
            self.ed[e2].next_in_ael = e1;
            self.ed[e1].prev_in_ael = e2;
            self.ed[e1].next_in_ael = next;
        } else if self.ed[e2].next_in_ael == e1 {
            let next = self.ed[e1].next_in_ael;
            if next != NIL {
                self.ed[next].prev_in_ael = e2;
            }
            let prev = self.ed[e2].prev_in_ael;
            if prev != NIL {
                self.ed[prev].next_in_ael = e1;
            }
            self.ed[e1].prev_in_ael = prev;
            self.ed[e1].next_in_ael = e2;
            self.ed[e2].prev_in_ael = e1;
            self.ed[e2].next_in_ael = next;
        } else {
            let next = self.ed[e1].next_in_ael;
            let prev = self.ed[e1].prev_in_ael;
            self.ed[e1].next_in_ael = self.ed[e2].next_in_ael;
            if self.ed[e1].next_in_ael != NIL {
                let n = self.ed[e1].next_in_ael;
                self.ed[n].prev_in_ael = e1;
            }
            self.ed[e1].prev_in_ael = self.ed[e2].prev_in_ael;
            if self.ed[e1].prev_in_ael != NIL {
                let n = self.ed[e1].prev_in_ael;
                self.ed[n].next_in_ael = e1;
            }
            self.ed[e2].next_in_ael = next;
            if next != NIL {
                self.ed[next].prev_in_ael = e2;
            }
            self.ed[e2].prev_in_ael = prev;
            if prev != NIL {
                self.ed[prev].next_in_ael = e2;
            }
        }
        if self.ed[e1].prev_in_ael == NIL {
            self.active = e1;
        } else if self.ed[e2].prev_in_ael == NIL {
            self.active = e2;
        }
    }

    fn delete_from_ael(&mut self, e: usize) {
        let ap = self.ed[e].prev_in_ael;
        let an = self.ed[e].next_in_ael;
        if ap == NIL && an == NIL && e != self.active {
            return;
        }
        if ap != NIL {
            self.ed[ap].next_in_ael = an;
        } else {
            self.active = an;
        }
        if an != NIL {
            self.ed[an].prev_in_ael = ap;
        }
        self.ed[e].next_in_ael = NIL;
        self.ed[e].prev_in_ael = NIL;
    }

    // ----------------------------------------------------------------- Clipper

    fn insert_maxima(&mut self, x: f64) {
        match self.maxima.binary_search_by(|v| v.partial_cmp(&x).unwrap()) {
            Ok(_) => {}
            Err(i) => self.maxima.insert(i, x),
        }
    }

    fn execute(&mut self, ct: ClipType, sft: PolyFillType, cft: PolyFillType) -> Hasil<Vec<Vec<P>>> {
        if self.has_open_paths {
            return galat("Error: PolyTree struct is needed for open path clipping.");
        }
        self.subj_fill = sft;
        self.clip_fill = cft;
        self.clip_type = ct;
        let ok = self.execute_internal();
        self.joins.clear();
        self.ghost_joins.clear();
        let mut out = Vec::new();
        if ok? {
            self.build_result(&mut out);
        }
        Ok(out)
    }

    fn execute_internal(&mut self) -> Hasil<bool> {
        self.reset();
        self.sorted = NIL;
        self.maxima.clear();
        let (ok, mut bot_y) = self.pop_scanbeam();
        if !ok {
            return Ok(false);
        }
        self.insert_local_minima_into_ael(bot_y);
        loop {
            let (ok, top_y) = self.pop_scanbeam();
            if !ok && self.current_lm == NIL {
                break;
            }
            self.process_horizontals()?;
            self.ghost_joins.clear();
            if !self.process_intersections(top_y) {
                return Ok(false);
            }
            self.process_edges_at_top_of_scanbeam(top_y)?;
            bot_y = top_y;
            self.insert_local_minima_into_ael(bot_y);
        }
        for i in 0..self.polyouts.len() {
            let or = self.polyouts[i];
            if or.pts == NIL || or.is_open {
                continue;
            }
            if (or.is_hole ^ self.reverse_solution) == (self.area_op(or.pts) > 0.0) {
                self.reverse_poly_pt_links(or.pts);
            }
        }
        self.join_common_edges();
        for i in 0..self.polyouts.len() {
            if self.polyouts[i].pts == NIL {
                continue;
            } else if self.polyouts[i].is_open {
                self.fixup_out_polyline(i);
            } else {
                self.fixup_out_polygon(i);
            }
        }
        if self.strictly_simple {
            self.do_simple_polygons();
        }
        Ok(true)
    }

    fn add_join(&mut self, op1: usize, op2: usize, off: P) {
        self.joins.push(Join { op1, op2, off });
    }

    fn add_ghost_join(&mut self, op: usize, off: P) {
        self.ghost_joins.push(Join { op1: op, op2: NIL, off });
    }

    fn insert_local_minima_into_ael(&mut self, bot_y: f64) {
        while let Some(lm) = self.pop_local_minima(bot_y) {
            let lb = self.minima[lm].left;
            let rb = self.minima[lm].right;
            let mut op1 = NIL;
            if lb == NIL {
                self.insert_edge_into_ael(rb, NIL);
                self.set_winding_count(rb);
                if self.is_contributing(rb) {
                    op1 = self.add_out_pt(rb, self.ed[rb].bot);
                }
            } else if rb == NIL {
                self.insert_edge_into_ael(lb, NIL);
                self.set_winding_count(lb);
                if self.is_contributing(lb) {
                    op1 = self.add_out_pt(lb, self.ed[lb].bot);
                }
                self.insert_scanbeam(self.ed[lb].top.y);
            } else {
                self.insert_edge_into_ael(lb, NIL);
                self.insert_edge_into_ael(rb, lb);
                self.set_winding_count(lb);
                self.ed[rb].wind_cnt = self.ed[lb].wind_cnt;
                self.ed[rb].wind_cnt2 = self.ed[lb].wind_cnt2;
                if self.is_contributing(lb) {
                    op1 = self.add_local_min_poly(lb, rb, self.ed[lb].bot);
                }
                self.insert_scanbeam(self.ed[lb].top.y);
            }
            if rb != NIL {
                if self.is_horizontal(rb) {
                    if self.ed[rb].next_in_lml != NIL {
                        self.insert_scanbeam(self.ed[self.ed[rb].next_in_lml].top.y);
                    }
                    self.add_edge_to_sel(rb);
                } else {
                    self.insert_scanbeam(self.ed[rb].top.y);
                }
            }
            if lb == NIL || rb == NIL {
                continue;
            }
            if op1 != NIL && self.is_horizontal(rb) && !self.ghost_joins.is_empty() && self.ed[rb].wind_delta != 0 {
                for i in 0..self.ghost_joins.len() {
                    let j = self.ghost_joins[i];
                    if horz_segments_overlap(self.op[j.op1].pt.x, j.off.x, self.ed[rb].bot.x, self.ed[rb].top.x) {
                        self.add_join(j.op1, op1, j.off);
                    }
                }
            }
            let lp = self.ed[lb].prev_in_ael;
            if self.ed[lb].out_idx >= 0
                && lp != NIL
                && self.ed[lp].curr.x == self.ed[lb].bot.x
                && self.ed[lp].out_idx >= 0
                && slopes_eq4(self.ed[lp].curr, self.ed[lp].top, self.ed[lb].curr, self.ed[lb].top, self.use_full_range)
                && self.ed[lb].wind_delta != 0
                && self.ed[lp].wind_delta != 0
            {
                let op2 = self.add_out_pt(lp, self.ed[lb].bot);
                self.add_join(op1, op2, self.ed[lb].top);
            }
            if self.ed[lb].next_in_ael != rb {
                let rp = self.ed[rb].prev_in_ael;
                if self.ed[rb].out_idx >= 0
                    && self.ed[rp].out_idx >= 0
                    && slopes_eq4(self.ed[rp].curr, self.ed[rp].top, self.ed[rb].curr, self.ed[rb].top, self.use_full_range)
                    && self.ed[rb].wind_delta != 0
                    && self.ed[rp].wind_delta != 0
                {
                    let op2 = self.add_out_pt(rp, self.ed[rb].bot);
                    self.add_join(op1, op2, self.ed[rb].top);
                }
                let mut e = self.ed[lb].next_in_ael;
                if e != NIL {
                    while e != rb {
                        let c = self.ed[lb].curr;
                        self.intersect_edges(rb, e, c);
                        e = self.ed[e].next_in_ael;
                    }
                }
            }
        }
    }

    fn insert_edge_into_ael(&mut self, edge: usize, start: usize) {
        if self.active == NIL {
            self.ed[edge].prev_in_ael = NIL;
            self.ed[edge].next_in_ael = NIL;
            self.active = edge;
        } else if start == NIL && self.e2_inserts_before_e1(self.active, edge) {
            self.ed[edge].prev_in_ael = NIL;
            self.ed[edge].next_in_ael = self.active;
            let a = self.active;
            self.ed[a].prev_in_ael = edge;
            self.active = edge;
        } else {
            let mut s = if start == NIL { self.active } else { start };
            while self.ed[s].next_in_ael != NIL && !self.e2_inserts_before_e1(self.ed[s].next_in_ael, edge) {
                s = self.ed[s].next_in_ael;
            }
            let sn = self.ed[s].next_in_ael;
            self.ed[edge].next_in_ael = sn;
            if sn != NIL {
                self.ed[sn].prev_in_ael = edge;
            }
            self.ed[edge].prev_in_ael = s;
            self.ed[s].next_in_ael = edge;
        }
    }

    fn e2_inserts_before_e1(&self, e1: usize, e2: usize) -> bool {
        let (a, b) = (&self.ed[e1], &self.ed[e2]);
        if b.curr.x == a.curr.x {
            if b.top.y > a.top.y { b.top.x < self.top_x(e1, b.top.y) } else { a.top.x > self.top_x(e2, a.top.y) }
        } else {
            b.curr.x < a.curr.x
        }
    }

    fn fill_of(&self, e: usize) -> (PolyFillType, PolyFillType) {
        if self.ed[e].poly_typ == PolyType::Subject { (self.subj_fill, self.clip_fill) } else { (self.clip_fill, self.subj_fill) }
    }

    fn is_even_odd_fill_type(&self, e: usize) -> bool {
        self.fill_of(e).0 == PolyFillType::EvenOdd
    }

    fn is_even_odd_alt_fill_type(&self, e: usize) -> bool {
        self.fill_of(e).1 == PolyFillType::EvenOdd
    }

    fn is_contributing(&self, e: usize) -> bool {
        let (pft, pft2) = self.fill_of(e);
        let ed = &self.ed[e];
        match pft {
            PolyFillType::EvenOdd => {
                if ed.wind_delta == 0 && ed.wind_cnt != 1 {
                    return false;
                }
            }
            PolyFillType::NonZero => {
                if ed.wind_cnt.abs() != 1 {
                    return false;
                }
            }
            PolyFillType::Positive => {
                if ed.wind_cnt != 1 {
                    return false;
                }
            }
            PolyFillType::Negative => {
                if ed.wind_cnt != -1 {
                    return false;
                }
            }
        }
        let wc2 = ed.wind_cnt2;
        let nol = |pft2| match pft2 {
            PolyFillType::EvenOdd | PolyFillType::NonZero => wc2 == 0,
            PolyFillType::Positive => wc2 <= 0,
            PolyFillType::Negative => wc2 >= 0,
        };
        let bukan_nol = |pft2| match pft2 {
            PolyFillType::EvenOdd | PolyFillType::NonZero => wc2 != 0,
            PolyFillType::Positive => wc2 > 0,
            PolyFillType::Negative => wc2 < 0,
        };
        match self.clip_type {
            ClipType::Intersection => bukan_nol(pft2),
            ClipType::Union => nol(pft2),
            ClipType::Difference => {
                if ed.poly_typ == PolyType::Subject {
                    nol(pft2)
                } else {
                    bukan_nol(pft2)
                }
            }
            ClipType::Xor => {
                if ed.wind_delta == 0 {
                    nol(pft2)
                } else {
                    true
                }
            }
        }
    }

    fn set_winding_count(&mut self, edge: usize) {
        let mut e = self.ed[edge].prev_in_ael;
        while e != NIL && (self.ed[e].poly_typ != self.ed[edge].poly_typ || self.ed[e].wind_delta == 0) {
            e = self.ed[e].prev_in_ael;
        }
        if e == NIL {
            let pft = if self.ed[edge].poly_typ == PolyType::Subject { self.subj_fill } else { self.clip_fill };
            if self.ed[edge].wind_delta == 0 {
                self.ed[edge].wind_cnt = if pft == PolyFillType::Negative { -1 } else { 1 };
            } else {
                self.ed[edge].wind_cnt = self.ed[edge].wind_delta;
            }
            self.ed[edge].wind_cnt2 = 0;
            e = self.active;
        } else if self.ed[edge].wind_delta == 0 && self.clip_type != ClipType::Union {
            self.ed[edge].wind_cnt = 1;
            self.ed[edge].wind_cnt2 = self.ed[e].wind_cnt2;
            e = self.ed[e].next_in_ael;
        } else if self.is_even_odd_fill_type(edge) {
            if self.ed[edge].wind_delta == 0 {
                let mut inside = true;
                let mut e2 = self.ed[e].prev_in_ael;
                while e2 != NIL {
                    if self.ed[e2].poly_typ == self.ed[e].poly_typ && self.ed[e2].wind_delta != 0 {
                        inside = !inside;
                    }
                    e2 = self.ed[e2].prev_in_ael;
                }
                self.ed[edge].wind_cnt = if inside { 0 } else { 1 };
            } else {
                self.ed[edge].wind_cnt = self.ed[edge].wind_delta;
            }
            self.ed[edge].wind_cnt2 = self.ed[e].wind_cnt2;
            e = self.ed[e].next_in_ael;
        } else {
            let (ewc, ewd) = (self.ed[e].wind_cnt, self.ed[e].wind_delta);
            let wd = self.ed[edge].wind_delta;
            if ewc * ewd < 0 {
                if ewc.abs() > 1 {
                    if ewd * wd < 0 {
                        self.ed[edge].wind_cnt = ewc;
                    } else {
                        self.ed[edge].wind_cnt = ewc + wd;
                    }
                } else {
                    self.ed[edge].wind_cnt = if wd == 0 { 1 } else { wd };
                }
            } else if wd == 0 {
                self.ed[edge].wind_cnt = if ewc < 0 { ewc - 1 } else { ewc + 1 };
            } else if ewd * wd < 0 {
                self.ed[edge].wind_cnt = ewc;
            } else {
                self.ed[edge].wind_cnt = ewc + wd;
            }
            self.ed[edge].wind_cnt2 = self.ed[e].wind_cnt2;
            e = self.ed[e].next_in_ael;
        }
        if self.is_even_odd_alt_fill_type(edge) {
            while e != edge {
                if self.ed[e].wind_delta != 0 {
                    self.ed[edge].wind_cnt2 = if self.ed[edge].wind_cnt2 == 0 { 1 } else { 0 };
                }
                e = self.ed[e].next_in_ael;
            }
        } else {
            while e != edge {
                self.ed[edge].wind_cnt2 += self.ed[e].wind_delta;
                e = self.ed[e].next_in_ael;
            }
        }
    }

    fn add_edge_to_sel(&mut self, edge: usize) {
        if self.sorted == NIL {
            self.sorted = edge;
            self.ed[edge].prev_in_sel = NIL;
            self.ed[edge].next_in_sel = NIL;
        } else {
            self.ed[edge].next_in_sel = self.sorted;
            self.ed[edge].prev_in_sel = NIL;
            let s = self.sorted;
            self.ed[s].prev_in_sel = edge;
            self.sorted = edge;
        }
    }

    fn pop_edge_from_sel(&mut self) -> Option<usize> {
        let e = self.sorted;
        if e == NIL {
            return None;
        }
        self.sorted = self.ed[e].next_in_sel;
        if self.sorted != NIL {
            let s = self.sorted;
            self.ed[s].prev_in_sel = NIL;
        }
        self.ed[e].next_in_sel = NIL;
        self.ed[e].prev_in_sel = NIL;
        Some(e)
    }

    fn copy_ael_to_sel(&mut self) {
        let mut e = self.active;
        self.sorted = e;
        while e != NIL {
            self.ed[e].prev_in_sel = self.ed[e].prev_in_ael;
            self.ed[e].next_in_sel = self.ed[e].next_in_ael;
            e = self.ed[e].next_in_ael;
        }
    }

    fn swap_positions_in_sel(&mut self, e1: usize, e2: usize) {
        if self.ed[e1].next_in_sel == NIL && self.ed[e1].prev_in_sel == NIL {
            return;
        }
        if self.ed[e2].next_in_sel == NIL && self.ed[e2].prev_in_sel == NIL {
            return;
        }
        if self.ed[e1].next_in_sel == e2 {
            let next = self.ed[e2].next_in_sel;
            if next != NIL {
                self.ed[next].prev_in_sel = e1;
            }
            let prev = self.ed[e1].prev_in_sel;
            if prev != NIL {
                self.ed[prev].next_in_sel = e2;
            }
            self.ed[e2].prev_in_sel = prev;
            self.ed[e2].next_in_sel = e1;
            self.ed[e1].prev_in_sel = e2;
            self.ed[e1].next_in_sel = next;
        } else if self.ed[e2].next_in_sel == e1 {
            let next = self.ed[e1].next_in_sel;
            if next != NIL {
                self.ed[next].prev_in_sel = e2;
            }
            let prev = self.ed[e2].prev_in_sel;
            if prev != NIL {
                self.ed[prev].next_in_sel = e1;
            }
            self.ed[e1].prev_in_sel = prev;
            self.ed[e1].next_in_sel = e2;
            self.ed[e2].prev_in_sel = e1;
            self.ed[e2].next_in_sel = next;
        } else {
            let next = self.ed[e1].next_in_sel;
            let prev = self.ed[e1].prev_in_sel;
            self.ed[e1].next_in_sel = self.ed[e2].next_in_sel;
            if self.ed[e1].next_in_sel != NIL {
                let n = self.ed[e1].next_in_sel;
                self.ed[n].prev_in_sel = e1;
            }
            self.ed[e1].prev_in_sel = self.ed[e2].prev_in_sel;
            if self.ed[e1].prev_in_sel != NIL {
                let n = self.ed[e1].prev_in_sel;
                self.ed[n].next_in_sel = e1;
            }
            self.ed[e2].next_in_sel = next;
            if next != NIL {
                self.ed[next].prev_in_sel = e2;
            }
            self.ed[e2].prev_in_sel = prev;
            if prev != NIL {
                self.ed[prev].next_in_sel = e2;
            }
        }
        if self.ed[e1].prev_in_sel == NIL {
            self.sorted = e1;
        } else if self.ed[e2].prev_in_sel == NIL {
            self.sorted = e2;
        }
    }

    fn add_local_max_poly(&mut self, e1: usize, e2: usize, pt: P) {
        self.add_out_pt(e1, pt);
        if self.ed[e2].wind_delta == 0 {
            self.add_out_pt(e2, pt);
        }
        if self.ed[e1].out_idx == self.ed[e2].out_idx {
            self.ed[e1].out_idx = -1;
            self.ed[e2].out_idx = -1;
        } else if self.ed[e1].out_idx < self.ed[e2].out_idx {
            self.append_polygon(e1, e2);
        } else {
            self.append_polygon(e2, e1);
        }
    }

    fn add_local_min_poly(&mut self, e1: usize, e2: usize, pt: P) -> usize {
        let result;
        let e;
        let prev_e;
        if self.is_horizontal(e2) || self.ed[e1].dx > self.ed[e2].dx {
            result = self.add_out_pt(e1, pt);
            self.ed[e2].out_idx = self.ed[e1].out_idx;
            self.ed[e1].side = Side::Left;
            self.ed[e2].side = Side::Right;
            e = e1;
            prev_e = if self.ed[e].prev_in_ael == e2 { self.ed[e2].prev_in_ael } else { self.ed[e].prev_in_ael };
        } else {
            result = self.add_out_pt(e2, pt);
            self.ed[e1].out_idx = self.ed[e2].out_idx;
            self.ed[e1].side = Side::Right;
            self.ed[e2].side = Side::Left;
            e = e2;
            prev_e = if self.ed[e].prev_in_ael == e1 { self.ed[e1].prev_in_ael } else { self.ed[e].prev_in_ael };
        }
        if prev_e != NIL && self.ed[prev_e].out_idx >= 0 && self.ed[prev_e].top.y < pt.y && self.ed[e].top.y < pt.y {
            let x_prev = self.top_x(prev_e, pt.y);
            let x_e = self.top_x(e, pt.y);
            if x_prev == x_e
                && self.ed[e].wind_delta != 0
                && self.ed[prev_e].wind_delta != 0
                && slopes_eq4(p(x_prev, pt.y), self.ed[prev_e].top, p(x_e, pt.y), self.ed[e].top, self.use_full_range)
            {
                let out_pt = self.add_out_pt(prev_e, pt);
                self.add_join(result, out_pt, self.ed[e].top);
            }
        }
        result
    }

    fn add_out_pt(&mut self, e: usize, pt: P) -> usize {
        if self.ed[e].out_idx < 0 {
            let or = self.create_out_rec();
            self.polyouts[or].is_open = self.ed[e].wind_delta == 0;
            let nop = self.new_op(self.polyouts[or].idx, pt);
            self.polyouts[or].pts = nop;
            if !self.polyouts[or].is_open {
                self.set_hole_state(e, or);
            }
            self.ed[e].out_idx = self.polyouts[or].idx as i32;
            nop
        } else {
            let or = self.ed[e].out_idx as usize;
            let op = self.polyouts[or].pts;
            let to_front = self.ed[e].side == Side::Left;
            if to_front && pt == self.op[op].pt {
                return op;
            } else if !to_front && pt == self.op[self.op[op].prev].pt {
                return self.op[op].prev;
            }
            let nop = self.new_op(self.polyouts[or].idx, pt);
            let opp = self.op[op].prev;
            self.op[nop].next = op;
            self.op[nop].prev = opp;
            self.op[opp].next = nop;
            self.op[op].prev = nop;
            if to_front {
                self.polyouts[or].pts = nop;
            }
            nop
        }
    }

    fn get_last_out_pt(&self, e: usize) -> usize {
        let or = &self.polyouts[self.ed[e].out_idx as usize];
        if self.ed[e].side == Side::Left { or.pts } else { self.op[or.pts].prev }
    }

    fn set_hole_state(&mut self, e: usize, or: usize) {
        let mut e2 = self.ed[e].prev_in_ael;
        let mut e_tmp = NIL;
        while e2 != NIL {
            if self.ed[e2].out_idx >= 0 && self.ed[e2].wind_delta != 0 {
                if e_tmp == NIL {
                    e_tmp = e2;
                } else if self.ed[e_tmp].out_idx == self.ed[e2].out_idx {
                    e_tmp = NIL;
                }
            }
            e2 = self.ed[e2].prev_in_ael;
        }
        if e_tmp == NIL {
            self.polyouts[or].first_left = NIL;
            self.polyouts[or].is_hole = false;
        } else {
            let fl = self.ed[e_tmp].out_idx as usize;
            self.polyouts[or].first_left = fl;
            self.polyouts[or].is_hole = !self.polyouts[fl].is_hole;
        }
    }

    fn first_is_bottom_pt(&self, b1: usize, b2: usize) -> bool {
        let o = &self.op;
        let mut q = o[b1].prev;
        while o[q].pt == o[b1].pt && q != b1 {
            q = o[q].prev;
        }
        let dx1p = get_dx(o[b1].pt, o[q].pt).abs();
        q = o[b1].next;
        while o[q].pt == o[b1].pt && q != b1 {
            q = o[q].next;
        }
        let dx1n = get_dx(o[b1].pt, o[q].pt).abs();
        q = o[b2].prev;
        while o[q].pt == o[b2].pt && q != b2 {
            q = o[q].prev;
        }
        let dx2p = get_dx(o[b2].pt, o[q].pt).abs();
        q = o[b2].next;
        while o[q].pt == o[b2].pt && q != b2 {
            q = o[q].next;
        }
        let dx2n = get_dx(o[b2].pt, o[q].pt).abs();
        if dx1p.max(dx1n) == dx2p.max(dx2n) && dx1p.min(dx1n) == dx2p.min(dx2n) {
            self.area_op(b1) > 0.0
        } else {
            (dx1p >= dx2p && dx1p >= dx2n) || (dx1n >= dx2p && dx1n >= dx2n)
        }
    }

    fn get_bottom_pt(&self, mut pp: usize) -> usize {
        let o = &self.op;
        let mut dups = NIL;
        let mut q = o[pp].next;
        while q != pp {
            if o[q].pt.y > o[pp].pt.y {
                pp = q;
                dups = NIL;
            } else if o[q].pt.y == o[pp].pt.y && o[q].pt.x <= o[pp].pt.x {
                if o[q].pt.x < o[pp].pt.x {
                    dups = NIL;
                    pp = q;
                } else if o[q].next != pp && o[q].prev != pp {
                    dups = q;
                }
            }
            q = o[q].next;
        }
        if dups != NIL {
            while dups != q {
                if !self.first_is_bottom_pt(q, dups) {
                    pp = dups;
                }
                dups = o[dups].next;
                while o[dups].pt != o[pp].pt {
                    dups = o[dups].next;
                }
            }
        }
        pp
    }

    fn get_lowermost_rec(&mut self, or1: usize, or2: usize) -> usize {
        if self.polyouts[or1].bottom_pt == NIL {
            self.polyouts[or1].bottom_pt = self.get_bottom_pt(self.polyouts[or1].pts);
        }
        if self.polyouts[or2].bottom_pt == NIL {
            self.polyouts[or2].bottom_pt = self.get_bottom_pt(self.polyouts[or2].pts);
        }
        let b1 = self.polyouts[or1].bottom_pt;
        let b2 = self.polyouts[or2].bottom_pt;
        let (p1, p2) = (self.op[b1].pt, self.op[b2].pt);
        if p1.y > p2.y {
            or1
        } else if p1.y < p2.y {
            or2
        } else if p1.x < p2.x {
            or1
        } else if p1.x > p2.x {
            or2
        } else if self.op[b1].next == b1 {
            or2
        } else if self.op[b2].next == b2 {
            or1
        } else if self.first_is_bottom_pt(b1, b2) {
            or1
        } else {
            or2
        }
    }

    fn outrec1_right_of_outrec2(&self, mut or1: usize, or2: usize) -> bool {
        loop {
            or1 = self.polyouts[or1].first_left;
            if or1 == or2 {
                return true;
            }
            if or1 == NIL {
                return false;
            }
        }
    }

    fn get_out_rec(&self, idx: usize) -> usize {
        let mut r = idx;
        while r != self.polyouts[r].idx {
            r = self.polyouts[r].idx;
        }
        r
    }

    fn append_polygon(&mut self, e1: usize, e2: usize) {
        let or1 = self.ed[e1].out_idx as usize;
        let or2 = self.ed[e2].out_idx as usize;
        let hole_state_rec = if self.outrec1_right_of_outrec2(or1, or2) {
            or2
        } else if self.outrec1_right_of_outrec2(or2, or1) {
            or1
        } else {
            self.get_lowermost_rec(or1, or2)
        };
        let p1_lft = self.polyouts[or1].pts;
        let p1_rt = self.op[p1_lft].prev;
        let p2_lft = self.polyouts[or2].pts;
        let p2_rt = self.op[p2_lft].prev;
        if self.ed[e1].side == Side::Left {
            if self.ed[e2].side == Side::Left {
                self.reverse_poly_pt_links(p2_lft);
                self.op[p2_lft].next = p1_lft;
                self.op[p1_lft].prev = p2_lft;
                self.op[p1_rt].next = p2_rt;
                self.op[p2_rt].prev = p1_rt;
                self.polyouts[or1].pts = p2_rt;
            } else {
                self.op[p2_rt].next = p1_lft;
                self.op[p1_lft].prev = p2_rt;
                self.op[p2_lft].prev = p1_rt;
                self.op[p1_rt].next = p2_lft;
                self.polyouts[or1].pts = p2_lft;
            }
        } else if self.ed[e2].side == Side::Right {
            self.reverse_poly_pt_links(p2_lft);
            self.op[p1_rt].next = p2_rt;
            self.op[p2_rt].prev = p1_rt;
            self.op[p2_lft].next = p1_lft;
            self.op[p1_lft].prev = p2_lft;
        } else {
            self.op[p1_rt].next = p2_lft;
            self.op[p2_lft].prev = p1_rt;
            self.op[p1_lft].prev = p2_rt;
            self.op[p2_rt].next = p1_lft;
        }
        self.polyouts[or1].bottom_pt = NIL;
        if hole_state_rec == or2 {
            if self.polyouts[or2].first_left != or1 {
                self.polyouts[or1].first_left = self.polyouts[or2].first_left;
            }
            self.polyouts[or1].is_hole = self.polyouts[or2].is_hole;
        }
        self.polyouts[or2].pts = NIL;
        self.polyouts[or2].bottom_pt = NIL;
        self.polyouts[or2].first_left = or1;
        let ok_idx = self.ed[e1].out_idx;
        let obsolete_idx = self.ed[e2].out_idx;
        self.ed[e1].out_idx = -1;
        self.ed[e2].out_idx = -1;
        let mut e = self.active;
        while e != NIL {
            if self.ed[e].out_idx == obsolete_idx {
                self.ed[e].out_idx = ok_idx;
                self.ed[e].side = self.ed[e1].side;
                break;
            }
            e = self.ed[e].next_in_ael;
        }
        self.polyouts[or2].idx = self.polyouts[or1].idx;
    }

    fn reverse_poly_pt_links(&mut self, pp: usize) {
        if pp == NIL {
            return;
        }
        let mut pp1 = pp;
        loop {
            let pp2 = self.op[pp1].next;
            self.op[pp1].next = self.op[pp1].prev;
            self.op[pp1].prev = pp2;
            pp1 = pp2;
            if pp1 == pp {
                break;
            }
        }
    }

    fn swap_sides(&mut self, e1: usize, e2: usize) {
        let s = self.ed[e1].side;
        self.ed[e1].side = self.ed[e2].side;
        self.ed[e2].side = s;
    }

    fn swap_poly_indexes(&mut self, e1: usize, e2: usize) {
        let o = self.ed[e1].out_idx;
        self.ed[e1].out_idx = self.ed[e2].out_idx;
        self.ed[e2].out_idx = o;
    }

    fn intersect_edges(&mut self, e1: usize, e2: usize, pt: P) {
        let e1c = self.ed[e1].out_idx >= 0;
        let e2c = self.ed[e2].out_idx >= 0;
        // use_lines = true
        if self.ed[e1].wind_delta == 0 || self.ed[e2].wind_delta == 0 {
            let (a, b) = (&self.ed[e1], &self.ed[e2]);
            if a.wind_delta == 0 && b.wind_delta == 0 {
                return;
            } else if a.poly_typ == b.poly_typ && a.wind_delta != b.wind_delta && self.clip_type == ClipType::Union {
                if a.wind_delta == 0 {
                    if e2c {
                        self.add_out_pt(e1, pt);
                        if e1c {
                            self.ed[e1].out_idx = -1;
                        }
                    }
                } else if e1c {
                    self.add_out_pt(e2, pt);
                    if e2c {
                        self.ed[e2].out_idx = -1;
                    }
                }
            } else if a.poly_typ != b.poly_typ {
                if a.wind_delta == 0 && b.wind_cnt.abs() == 1 && (self.clip_type != ClipType::Union || b.wind_cnt2 == 0) {
                    self.add_out_pt(e1, pt);
                    if e1c {
                        self.ed[e1].out_idx = -1;
                    }
                } else if b.wind_delta == 0 && a.wind_cnt.abs() == 1 && (self.clip_type != ClipType::Union || a.wind_cnt2 == 0) {
                    self.add_out_pt(e2, pt);
                    if e2c {
                        self.ed[e2].out_idx = -1;
                    }
                }
            }
            return;
        }
        if self.ed[e1].poly_typ == self.ed[e2].poly_typ {
            if self.is_even_odd_fill_type(e1) {
                let w = self.ed[e1].wind_cnt;
                self.ed[e1].wind_cnt = self.ed[e2].wind_cnt;
                self.ed[e2].wind_cnt = w;
            } else {
                if self.ed[e1].wind_cnt + self.ed[e2].wind_delta == 0 {
                    self.ed[e1].wind_cnt = -self.ed[e1].wind_cnt;
                } else {
                    self.ed[e1].wind_cnt += self.ed[e2].wind_delta;
                }
                if self.ed[e2].wind_cnt - self.ed[e1].wind_delta == 0 {
                    self.ed[e2].wind_cnt = -self.ed[e2].wind_cnt;
                } else {
                    self.ed[e2].wind_cnt -= self.ed[e1].wind_delta;
                }
            }
        } else {
            if !self.is_even_odd_fill_type(e2) {
                self.ed[e1].wind_cnt2 += self.ed[e2].wind_delta;
            } else {
                self.ed[e1].wind_cnt2 = if self.ed[e1].wind_cnt2 == 0 { 1 } else { 0 };
            }
            if !self.is_even_odd_fill_type(e1) {
                self.ed[e2].wind_cnt2 -= self.ed[e1].wind_delta;
            } else {
                self.ed[e2].wind_cnt2 = if self.ed[e2].wind_cnt2 == 0 { 1 } else { 0 };
            }
        }
        let (e1ft, e1ft2) = self.fill_of(e1);
        let (e2ft, e2ft2) = self.fill_of(e2);
        let wc = |ft, w: i32| match ft {
            PolyFillType::Positive => w,
            PolyFillType::Negative => -w,
            _ => w.abs(),
        };
        let e1wc = wc(e1ft, self.ed[e1].wind_cnt);
        let e2wc = wc(e2ft, self.ed[e2].wind_cnt);
        if e1c && e2c {
            if (e1wc != 0 && e1wc != 1) || (e2wc != 0 && e2wc != 1) || (self.ed[e1].poly_typ != self.ed[e2].poly_typ && self.clip_type != ClipType::Xor) {
                self.add_local_max_poly(e1, e2, pt);
            } else {
                self.add_out_pt(e1, pt);
                self.add_out_pt(e2, pt);
                self.swap_sides(e1, e2);
                self.swap_poly_indexes(e1, e2);
            }
        } else if e1c {
            if e2wc == 0 || e2wc == 1 {
                self.add_out_pt(e1, pt);
                self.swap_sides(e1, e2);
                self.swap_poly_indexes(e1, e2);
            }
        } else if e2c {
            if e1wc == 0 || e1wc == 1 {
                self.add_out_pt(e2, pt);
                self.swap_sides(e1, e2);
                self.swap_poly_indexes(e1, e2);
            }
        } else if (e1wc == 0 || e1wc == 1) && (e2wc == 0 || e2wc == 1) {
            let e1wc2 = wc(e1ft2, self.ed[e1].wind_cnt2);
            let e2wc2 = wc(e2ft2, self.ed[e2].wind_cnt2);
            if self.ed[e1].poly_typ != self.ed[e2].poly_typ {
                self.add_local_min_poly(e1, e2, pt);
            } else if e1wc == 1 && e2wc == 1 {
                match self.clip_type {
                    ClipType::Intersection => {
                        if e1wc2 > 0 && e2wc2 > 0 {
                            self.add_local_min_poly(e1, e2, pt);
                        }
                    }
                    ClipType::Union => {
                        if e1wc2 <= 0 && e2wc2 <= 0 {
                            self.add_local_min_poly(e1, e2, pt);
                        }
                    }
                    ClipType::Difference => {
                        let t = self.ed[e1].poly_typ;
                        if (t == PolyType::Clip && e1wc2 > 0 && e2wc2 > 0) || (t == PolyType::Subject && e1wc2 <= 0 && e2wc2 <= 0) {
                            self.add_local_min_poly(e1, e2, pt);
                        }
                    }
                    ClipType::Xor => {
                        self.add_local_min_poly(e1, e2, pt);
                    }
                }
            } else {
                self.swap_sides(e1, e2);
            }
        }
    }

    fn process_horizontals(&mut self) -> Hasil<()> {
        while let Some(e) = self.pop_edge_from_sel() {
            self.process_horizontal(e)?;
        }
        Ok(())
    }

    fn horz_direction(&self, e: usize) -> (Dir, f64, f64) {
        let ed = &self.ed[e];
        if ed.bot.x < ed.top.x { (Dir::LeftToRight, ed.bot.x, ed.top.x) } else { (Dir::RightToLeft, ed.top.x, ed.bot.x) }
    }

    fn next_in_ael_dir(&self, e: usize, d: Dir) -> usize {
        if d == Dir::LeftToRight { self.ed[e].next_in_ael } else { self.ed[e].prev_in_ael }
    }

    fn process_horizontal(&mut self, mut horz: usize) -> Hasil<()> {
        let (mut dir, mut horz_left, mut horz_right) = self.horz_direction(horz);
        let is_open = self.ed[horz].wind_delta == 0;
        let mut e_last_horz = horz;
        let mut e_max_pair = NIL;
        while self.ed[e_last_horz].next_in_lml != NIL && self.is_horizontal(self.ed[e_last_horz].next_in_lml) {
            e_last_horz = self.ed[e_last_horz].next_in_lml;
        }
        if self.ed[e_last_horz].next_in_lml == NIL {
            e_max_pair = self.get_maxima_pair(e_last_horz);
        }
        // currMax: indeks ke self.maxima (Next = +1, Prev = −1)
        let nmax = self.maxima.len();
        let mut cur_max: Option<usize> = None;
        if nmax > 0 {
            if dir == Dir::LeftToRight {
                let mut i = 0;
                while i < nmax && self.maxima[i] <= self.ed[horz].bot.x {
                    i += 1;
                }
                cur_max = if i < nmax && self.maxima[i] >= self.ed[e_last_horz].top.x {
                    None
                } else if i < nmax {
                    Some(i)
                } else {
                    None
                };
            } else {
                let mut i = 0;
                while i + 1 < nmax && self.maxima[i + 1] < self.ed[horz].bot.x {
                    i += 1;
                }
                cur_max = if self.maxima[i] <= self.ed[e_last_horz].top.x { None } else { Some(i) };
            }
        }
        let mut op1 = NIL;
        loop {
            let is_last_horz = horz == e_last_horz;
            let mut e = self.next_in_ael_dir(horz, dir);
            while e != NIL {
                if let Some(mut i) = cur_max {
                    if dir == Dir::LeftToRight {
                        loop {
                            if self.maxima[i] >= self.ed[e].curr.x {
                                cur_max = Some(i);
                                break;
                            }
                            if self.ed[horz].out_idx >= 0 && !is_open {
                                let q = p(self.maxima[i], self.ed[horz].bot.y);
                                self.add_out_pt(horz, q);
                            }
                            if i + 1 < nmax {
                                i += 1;
                            } else {
                                cur_max = None;
                                break;
                            }
                        }
                    } else {
                        loop {
                            if self.maxima[i] <= self.ed[e].curr.x {
                                cur_max = Some(i);
                                break;
                            }
                            if self.ed[horz].out_idx >= 0 && !is_open {
                                let q = p(self.maxima[i], self.ed[horz].bot.y);
                                self.add_out_pt(horz, q);
                            }
                            if i > 0 {
                                i -= 1;
                            } else {
                                cur_max = None;
                                break;
                            }
                        }
                    }
                }
                if (dir == Dir::LeftToRight && self.ed[e].curr.x > horz_right) || (dir == Dir::RightToLeft && self.ed[e].curr.x < horz_left) {
                    break;
                }
                let hn = self.ed[horz].next_in_lml;
                if self.ed[e].curr.x == self.ed[horz].top.x && hn != NIL && self.ed[e].dx < self.ed[hn].dx {
                    break;
                }
                if self.ed[horz].out_idx >= 0 && !is_open {
                    op1 = self.add_out_pt(horz, self.ed[e].curr);
                    let mut enh = self.sorted;
                    while enh != NIL {
                        if self.ed[enh].out_idx >= 0 && horz_segments_overlap(self.ed[horz].bot.x, self.ed[horz].top.x, self.ed[enh].bot.x, self.ed[enh].top.x)
                        {
                            let op2 = self.get_last_out_pt(enh);
                            self.add_join(op2, op1, self.ed[enh].top);
                        }
                        enh = self.ed[enh].next_in_sel;
                    }
                    self.add_ghost_join(op1, self.ed[horz].bot);
                }
                if e == e_max_pair && is_last_horz {
                    if self.ed[horz].out_idx >= 0 {
                        self.add_local_max_poly(horz, e_max_pair, self.ed[horz].top);
                    }
                    self.delete_from_ael(horz);
                    self.delete_from_ael(e_max_pair);
                    return Ok(());
                }
                let q = p(self.ed[e].curr.x, self.ed[horz].curr.y);
                if dir == Dir::LeftToRight {
                    self.intersect_edges(horz, e, q);
                } else {
                    self.intersect_edges(e, horz, q);
                }
                let e_next = self.next_in_ael_dir(e, dir);
                self.swap_positions_in_ael(horz, e);
                e = e_next;
            }
            let hn = self.ed[horz].next_in_lml;
            if hn == NIL || !self.is_horizontal(hn) {
                break;
            }
            horz = self.update_edge_into_ael(horz)?;
            if self.ed[horz].out_idx >= 0 {
                self.add_out_pt(horz, self.ed[horz].bot);
            }
            (dir, horz_left, horz_right) = self.horz_direction(horz);
        }
        if self.ed[horz].out_idx >= 0 && op1 == NIL {
            op1 = self.get_last_out_pt(horz);
            let mut enh = self.sorted;
            while enh != NIL {
                if self.ed[enh].out_idx >= 0 && horz_segments_overlap(self.ed[horz].bot.x, self.ed[horz].top.x, self.ed[enh].bot.x, self.ed[enh].top.x) {
                    let op2 = self.get_last_out_pt(enh);
                    self.add_join(op2, op1, self.ed[enh].top);
                }
                enh = self.ed[enh].next_in_sel;
            }
            self.add_ghost_join(op1, self.ed[horz].top);
        }
        if self.ed[horz].next_in_lml != NIL {
            if self.ed[horz].out_idx >= 0 {
                op1 = self.add_out_pt(horz, self.ed[horz].top);
                horz = self.update_edge_into_ael(horz)?;
                if self.ed[horz].wind_delta == 0 {
                    return Ok(());
                }
                let ep = self.ed[horz].prev_in_ael;
                let en = self.ed[horz].next_in_ael;
                let hb = self.ed[horz].bot;
                // catatan: cabang ePrev di JS memeriksa `ePrev.WindDelta === 0` (C#: !== 0) — ditiru.
                if ep != NIL
                    && self.ed[ep].curr.x == hb.x
                    && self.ed[ep].curr.y == hb.y
                    && self.ed[ep].wind_delta == 0
                    && (self.ed[ep].out_idx >= 0 && self.ed[ep].curr.y > self.ed[ep].top.y && self.slopes_eq_e(horz, ep))
                {
                    let op2 = self.add_out_pt(ep, hb);
                    self.add_join(op1, op2, self.ed[horz].top);
                } else if en != NIL
                    && self.ed[en].curr.x == hb.x
                    && self.ed[en].curr.y == hb.y
                    && self.ed[en].wind_delta != 0
                    && self.ed[en].out_idx >= 0
                    && self.ed[en].curr.y > self.ed[en].top.y
                    && self.slopes_eq_e(horz, en)
                {
                    let op2 = self.add_out_pt(en, hb);
                    self.add_join(op1, op2, self.ed[horz].top);
                }
            } else {
                self.update_edge_into_ael(horz)?;
            }
        } else {
            if self.ed[horz].out_idx >= 0 {
                self.add_out_pt(horz, self.ed[horz].top);
            }
            self.delete_from_ael(horz);
        }
        Ok(())
    }

    fn is_maxima(&self, e: usize, y: f64) -> bool {
        e != NIL && self.ed[e].top.y == y && self.ed[e].next_in_lml == NIL
    }

    fn is_intermediate(&self, e: usize, y: f64) -> bool {
        self.ed[e].top.y == y && self.ed[e].next_in_lml != NIL
    }

    fn get_maxima_pair(&self, e: usize) -> usize {
        let ed = &self.ed;
        let (n, pv) = (ed[e].next, ed[e].prev);
        if ed[n].top == ed[e].top && ed[n].next_in_lml == NIL {
            n
        } else if ed[pv].top == ed[e].top && ed[pv].next_in_lml == NIL {
            pv
        } else {
            NIL
        }
    }

    fn get_maxima_pair_ex(&self, e: usize) -> usize {
        let r = self.get_maxima_pair(e);
        if r == NIL || self.ed[r].out_idx == SKIP || (self.ed[r].next_in_ael == self.ed[r].prev_in_ael && !self.is_horizontal(r)) {
            return NIL;
        }
        r
    }

    fn process_intersections(&mut self, top_y: f64) -> bool {
        if self.active == NIL {
            return true;
        }
        self.build_intersect_list(top_y);
        if self.ilist.is_empty() {
            return true;
        }
        if self.ilist.len() == 1 || self.fixup_intersection_order() {
            self.process_intersect_list();
        } else {
            return false;
        }
        self.sorted = NIL;
        true
    }

    fn build_intersect_list(&mut self, top_y: f64) {
        if self.active == NIL {
            return;
        }
        let mut e = self.active;
        self.sorted = e;
        while e != NIL {
            self.ed[e].prev_in_sel = self.ed[e].prev_in_ael;
            self.ed[e].next_in_sel = self.ed[e].next_in_ael;
            self.ed[e].curr.x = self.top_x(e, top_y);
            e = self.ed[e].next_in_ael;
        }
        let mut is_modified = true;
        while is_modified && self.sorted != NIL {
            is_modified = false;
            e = self.sorted;
            while self.ed[e].next_in_sel != NIL {
                let en = self.ed[e].next_in_sel;
                if self.ed[e].curr.x > self.ed[en].curr.x {
                    let mut pt = self.intersect_point(e, en);
                    if pt.y < top_y {
                        pt = p(self.top_x(e, top_y), top_y);
                    }
                    self.ilist.push(INode { e1: e, e2: en, pt });
                    self.swap_positions_in_sel(e, en);
                    is_modified = true;
                } else {
                    e = en;
                }
            }
            let pv = self.ed[e].prev_in_sel;
            if pv != NIL {
                self.ed[pv].next_in_sel = NIL;
            } else {
                break;
            }
        }
        self.sorted = NIL;
    }

    fn edges_adjacent(&self, n: &INode) -> bool {
        self.ed[n.e1].next_in_sel == n.e2 || self.ed[n.e1].prev_in_sel == n.e2
    }

    fn fixup_intersection_order(&mut self) -> bool {
        // Array.prototype.sort V8 (TimSort, stabil); pembanding: tanda dari node2.Y − node1.Y
        self.ilist.sort_by(|a, b| {
            let i = b.pt.y - a.pt.y;
            if i > 0.0 {
                std::cmp::Ordering::Greater
            } else if i < 0.0 {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        });
        self.copy_ael_to_sel();
        let cnt = self.ilist.len();
        for i in 0..cnt {
            if !self.edges_adjacent(&self.ilist[i]) {
                let mut j = i + 1;
                while j < cnt && !self.edges_adjacent(&self.ilist[j]) {
                    j += 1;
                }
                if j == cnt {
                    return false;
                }
                self.ilist.swap(i, j);
            }
            let n = self.ilist[i];
            self.swap_positions_in_sel(n.e1, n.e2);
        }
        true
    }

    fn process_intersect_list(&mut self) {
        for i in 0..self.ilist.len() {
            let n = self.ilist[i];
            self.intersect_edges(n.e1, n.e2, n.pt);
            self.swap_positions_in_ael(n.e1, n.e2);
        }
        self.ilist.clear();
    }

    fn intersect_point(&self, e1: usize, e2: usize) -> P {
        let (a, b) = (&self.ed[e1], &self.ed[e2]);
        let mut ip = p(0.0, 0.0);
        if a.dx == b.dx {
            ip.y = a.curr.y;
            ip.x = self.top_x(e1, ip.y);
            return ip;
        }
        if a.delta.x == 0.0 {
            ip.x = a.bot.x;
            if self.is_horizontal(e2) {
                ip.y = b.bot.y;
            } else {
                let b2 = b.bot.y - (b.bot.x / b.dx);
                ip.y = round(ip.x / b.dx + b2);
            }
        } else if b.delta.x == 0.0 {
            ip.x = b.bot.x;
            if self.is_horizontal(e1) {
                ip.y = a.bot.y;
            } else {
                let b1 = a.bot.y - (a.bot.x / a.dx);
                ip.y = round(ip.x / a.dx + b1);
            }
        } else {
            let b1 = a.bot.x - a.bot.y * a.dx;
            let b2 = b.bot.x - b.bot.y * b.dx;
            let q = (b2 - b1) / (a.dx - b.dx);
            ip.y = round(q);
            if a.dx.abs() < b.dx.abs() {
                ip.x = round(a.dx * q + b1);
            } else {
                ip.x = round(b.dx * q + b2);
            }
        }
        if ip.y < a.top.y || ip.y < b.top.y {
            if a.top.y > b.top.y {
                ip.y = a.top.y;
                ip.x = self.top_x(e2, a.top.y);
                return ip;
            } else {
                ip.y = b.top.y;
            }
            if a.dx.abs() < b.dx.abs() {
                ip.x = self.top_x(e1, ip.y);
            } else {
                ip.x = self.top_x(e2, ip.y);
            }
        }
        if ip.y > a.curr.y {
            ip.y = a.curr.y;
            if a.dx.abs() > b.dx.abs() {
                ip.x = self.top_x(e2, ip.y);
            } else {
                ip.x = self.top_x(e1, ip.y);
            }
        }
        ip
    }

    fn process_edges_at_top_of_scanbeam(&mut self, top_y: f64) -> Hasil<()> {
        let mut e = self.active;
        while e != NIL {
            let mut is_max = self.is_maxima(e, top_y);
            if is_max {
                let mp = self.get_maxima_pair_ex(e);
                is_max = mp == NIL || !self.is_horizontal(mp);
            }
            if is_max {
                if self.strictly_simple {
                    self.insert_maxima(self.ed[e].top.x);
                }
                let ep = self.ed[e].prev_in_ael;
                self.do_maxima(e)?;
                e = if ep == NIL { self.active } else { self.ed[ep].next_in_ael };
            } else {
                if self.is_intermediate(e, top_y) && self.is_horizontal(self.ed[e].next_in_lml) {
                    e = self.update_edge_into_ael(e)?;
                    if self.ed[e].out_idx >= 0 {
                        self.add_out_pt(e, self.ed[e].bot);
                    }
                    self.add_edge_to_sel(e);
                } else {
                    self.ed[e].curr.x = self.top_x(e, top_y);
                    self.ed[e].curr.y = top_y;
                }
                if self.strictly_simple {
                    let ep = self.ed[e].prev_in_ael;
                    if self.ed[e].out_idx >= 0
                        && self.ed[e].wind_delta != 0
                        && ep != NIL
                        && self.ed[ep].out_idx >= 0
                        && self.ed[ep].curr.x == self.ed[e].curr.x
                        && self.ed[ep].wind_delta != 0
                    {
                        let ip = self.ed[e].curr;
                        let op = self.add_out_pt(ep, ip);
                        let op2 = self.add_out_pt(e, ip);
                        self.add_join(op, op2, ip);
                    }
                }
                e = self.ed[e].next_in_ael;
            }
        }
        self.process_horizontals()?;
        self.maxima.clear();
        e = self.active;
        while e != NIL {
            if self.is_intermediate(e, top_y) {
                let mut op = NIL;
                if self.ed[e].out_idx >= 0 {
                    op = self.add_out_pt(e, self.ed[e].top);
                }
                e = self.update_edge_into_ael(e)?;
                let ep = self.ed[e].prev_in_ael;
                let en = self.ed[e].next_in_ael;
                let eb = self.ed[e].bot;
                if ep != NIL
                    && self.ed[ep].curr.x == eb.x
                    && self.ed[ep].curr.y == eb.y
                    && op != NIL
                    && self.ed[ep].out_idx >= 0
                    && self.ed[ep].curr.y == self.ed[ep].top.y
                    && slopes_eq4(self.ed[e].curr, self.ed[e].top, self.ed[ep].curr, self.ed[ep].top, self.use_full_range)
                    && self.ed[e].wind_delta != 0
                    && self.ed[ep].wind_delta != 0
                {
                    // clipper.js memanggil `this.AddOutPt(ePrev2, e.Bot)` — variabel tak terdefinisi
                    // (ReferenceError di mode ketat). Ditiru sebagai galat.
                    return galat("ReferenceError: ePrev2 is not defined");
                } else if en != NIL
                    && self.ed[en].curr.x == eb.x
                    && self.ed[en].curr.y == eb.y
                    && op != NIL
                    && self.ed[en].out_idx >= 0
                    && self.ed[en].curr.y == self.ed[en].top.y
                    && slopes_eq4(self.ed[e].curr, self.ed[e].top, self.ed[en].curr, self.ed[en].top, self.use_full_range)
                    && self.ed[e].wind_delta != 0
                    && self.ed[en].wind_delta != 0
                {
                    let op2 = self.add_out_pt(en, eb);
                    self.add_join(op, op2, self.ed[e].top);
                }
            }
            e = self.ed[e].next_in_ael;
        }
        Ok(())
    }

    fn do_maxima(&mut self, e: usize) -> Hasil<()> {
        let mp = self.get_maxima_pair_ex(e);
        if mp == NIL {
            if self.ed[e].out_idx >= 0 {
                self.add_out_pt(e, self.ed[e].top);
            }
            self.delete_from_ael(e);
            return Ok(());
        }
        let mut en = self.ed[e].next_in_ael;
        while en != NIL && en != mp {
            let t = self.ed[e].top;
            self.intersect_edges(e, en, t);
            self.swap_positions_in_ael(e, en);
            en = self.ed[e].next_in_ael;
        }
        if self.ed[e].out_idx == -1 && self.ed[mp].out_idx == -1 {
            self.delete_from_ael(e);
            self.delete_from_ael(mp);
        } else if self.ed[e].out_idx >= 0 && self.ed[mp].out_idx >= 0 {
            if self.ed[e].out_idx >= 0 {
                self.add_local_max_poly(e, mp, self.ed[e].top);
            }
            self.delete_from_ael(e);
            self.delete_from_ael(mp);
        } else if self.ed[e].wind_delta == 0 {
            if self.ed[e].out_idx >= 0 {
                self.add_out_pt(e, self.ed[e].top);
                self.ed[e].out_idx = UNASSIGNED;
            }
            self.delete_from_ael(e);
            if self.ed[mp].out_idx >= 0 {
                self.add_out_pt(mp, self.ed[e].top);
                self.ed[mp].out_idx = UNASSIGNED;
            }
            self.delete_from_ael(mp);
        } else {
            return galat("DoMaxima error");
        }
        Ok(())
    }

    fn point_count(&self, pts: usize) -> usize {
        if pts == NIL {
            return 0;
        }
        let mut r = 0;
        let mut q = pts;
        loop {
            r += 1;
            q = self.op[q].next;
            if q == pts {
                break;
            }
        }
        r
    }

    fn build_result(&self, out: &mut Vec<Vec<P>>) {
        for or in &self.polyouts {
            if or.pts == NIL {
                continue;
            }
            let mut q = self.op[or.pts].prev;
            let cnt = self.point_count(q);
            if cnt < 2 {
                continue;
            }
            let mut pg = Vec::with_capacity(cnt);
            for _ in 0..cnt {
                pg.push(self.op[q].pt);
                q = self.op[q].prev;
            }
            out.push(pg);
        }
    }

    fn fixup_out_polyline(&mut self, or: usize) {
        let mut pp = self.polyouts[or].pts;
        let mut last_pp = self.op[pp].prev;
        while pp != last_pp {
            pp = self.op[pp].next;
            if self.op[pp].pt == self.op[self.op[pp].prev].pt {
                if pp == last_pp {
                    last_pp = self.op[pp].prev;
                }
                let tmp = self.op[pp].prev;
                let nx = self.op[pp].next;
                self.op[tmp].next = nx;
                self.op[nx].prev = tmp;
                pp = tmp;
            }
        }
        if pp == self.op[pp].prev {
            self.polyouts[or].pts = NIL;
        }
    }

    fn fixup_out_polygon(&mut self, or: usize) {
        let mut last_ok = NIL;
        self.polyouts[or].bottom_pt = NIL;
        let mut pp = self.polyouts[or].pts;
        let preserve_col = self.preserve_collinear || self.strictly_simple;
        loop {
            let (pv, nx) = (self.op[pp].prev, self.op[pp].next);
            if pv == pp || pv == nx {
                self.polyouts[or].pts = NIL;
                return;
            }
            let (a, b, c) = (self.op[pv].pt, self.op[pp].pt, self.op[nx].pt);
            if b == c || b == a || (slopes_eq3(a, b, c, self.use_full_range) && (!preserve_col || !pt2_is_between(a, b, c))) {
                last_ok = NIL;
                self.op[pv].next = nx;
                self.op[nx].prev = pv;
                pp = pv;
            } else if pp == last_ok {
                break;
            } else {
                if last_ok == NIL {
                    last_ok = pp;
                }
                pp = nx;
            }
        }
        self.polyouts[or].pts = pp;
    }

    fn dup_out_pt(&mut self, o: usize, insert_after: bool) -> usize {
        let r = self.new_op(self.op[o].idx, self.op[o].pt);
        if insert_after {
            let nx = self.op[o].next;
            self.op[r].next = nx;
            self.op[r].prev = o;
            self.op[nx].prev = r;
            self.op[o].next = r;
        } else {
            let pv = self.op[o].prev;
            self.op[r].prev = pv;
            self.op[r].next = o;
            self.op[pv].next = r;
            self.op[o].prev = r;
        }
        r
    }

    fn join_horz(&mut self, mut op1: usize, mut op1b: usize, mut op2: usize, mut op2b: usize, pt: P, discard_left: bool) -> bool {
        let dir1 = if self.op[op1].pt.x > self.op[op1b].pt.x { Dir::RightToLeft } else { Dir::LeftToRight };
        let dir2 = if self.op[op2].pt.x > self.op[op2b].pt.x { Dir::RightToLeft } else { Dir::LeftToRight };
        if dir1 == dir2 {
            return false;
        }
        // langkah sama untuk op1 dan op2
        let langkah = |s: &mut Self, o: &mut usize, ob: &mut usize, d: Dir| {
            if d == Dir::LeftToRight {
                loop {
                    let n = s.op[*o].next;
                    if s.op[n].pt.x <= pt.x && s.op[n].pt.x >= s.op[*o].pt.x && s.op[n].pt.y == pt.y {
                        *o = n;
                    } else {
                        break;
                    }
                }
                if discard_left && s.op[*o].pt.x != pt.x {
                    *o = s.op[*o].next;
                }
                *ob = s.dup_out_pt(*o, !discard_left);
                if s.op[*ob].pt != pt {
                    *o = *ob;
                    s.op[*o].pt = pt;
                    *ob = s.dup_out_pt(*o, !discard_left);
                }
            } else {
                loop {
                    let n = s.op[*o].next;
                    if s.op[n].pt.x >= pt.x && s.op[n].pt.x <= s.op[*o].pt.x && s.op[n].pt.y == pt.y {
                        *o = n;
                    } else {
                        break;
                    }
                }
                if !discard_left && s.op[*o].pt.x != pt.x {
                    *o = s.op[*o].next;
                }
                *ob = s.dup_out_pt(*o, discard_left);
                if s.op[*ob].pt != pt {
                    *o = *ob;
                    s.op[*o].pt = pt;
                    *ob = s.dup_out_pt(*o, discard_left);
                }
            }
        };
        langkah(self, &mut op1, &mut op1b, dir1);
        langkah(self, &mut op2, &mut op2b, dir2);
        if (dir1 == Dir::LeftToRight) == discard_left {
            self.op[op1].prev = op2;
            self.op[op2].next = op1;
            self.op[op1b].next = op2b;
            self.op[op2b].prev = op1b;
        } else {
            self.op[op1].next = op2;
            self.op[op2].prev = op1;
            self.op[op1b].prev = op2b;
            self.op[op2b].next = op1b;
        }
        true
    }

    fn join_points(&mut self, ji: usize, or1: usize, or2: usize) -> bool {
        let j = self.joins[ji];
        let mut op1 = j.op1;
        let mut op2 = j.op2;
        let mut op1b;
        let mut op2b;
        let is_horizontal = self.op[j.op1].pt.y == j.off.y;
        if is_horizontal && j.off == self.op[j.op1].pt && j.off == self.op[j.op2].pt {
            if or1 != or2 {
                return false;
            }
            op1b = self.op[j.op1].next;
            while op1b != op1 && self.op[op1b].pt == j.off {
                op1b = self.op[op1b].next;
            }
            let reverse1 = self.op[op1b].pt.y > j.off.y;
            op2b = self.op[j.op2].next;
            while op2b != op2 && self.op[op2b].pt == j.off {
                op2b = self.op[op2b].next;
            }
            let reverse2 = self.op[op2b].pt.y > j.off.y;
            if reverse1 == reverse2 {
                return false;
            }
            if reverse1 {
                op1b = self.dup_out_pt(op1, false);
                op2b = self.dup_out_pt(op2, true);
                self.op[op1].prev = op2;
                self.op[op2].next = op1;
                self.op[op1b].next = op2b;
                self.op[op2b].prev = op1b;
            } else {
                op1b = self.dup_out_pt(op1, true);
                op2b = self.dup_out_pt(op2, false);
                self.op[op1].next = op2;
                self.op[op2].prev = op1;
                self.op[op1b].prev = op2b;
                self.op[op2b].next = op1b;
            }
            self.joins[ji].op1 = op1;
            self.joins[ji].op2 = op1b;
            true
        } else if is_horizontal {
            op1b = op1;
            while self.op[self.op[op1].prev].pt.y == self.op[op1].pt.y && self.op[op1].prev != op1b && self.op[op1].prev != op2 {
                op1 = self.op[op1].prev;
            }
            while self.op[self.op[op1b].next].pt.y == self.op[op1b].pt.y && self.op[op1b].next != op1 && self.op[op1b].next != op2 {
                op1b = self.op[op1b].next;
            }
            if self.op[op1b].next == op1 || self.op[op1b].next == op2 {
                return false;
            }
            op2b = op2;
            while self.op[self.op[op2].prev].pt.y == self.op[op2].pt.y && self.op[op2].prev != op2b && self.op[op2].prev != op1b {
                op2 = self.op[op2].prev;
            }
            while self.op[self.op[op2b].next].pt.y == self.op[op2b].pt.y && self.op[op2b].next != op2 && self.op[op2b].next != op1 {
                op2b = self.op[op2b].next;
            }
            if self.op[op2b].next == op2 || self.op[op2b].next == op1 {
                return false;
            }
            let (a1, a2, b1, b2) = (self.op[op1].pt.x, self.op[op1b].pt.x, self.op[op2].pt.x, self.op[op2b].pt.x);
            let (left, right) = if a1 < a2 {
                if b1 < b2 { (a1.max(b1), a2.min(b2)) } else { (a1.max(b2), a2.min(b1)) }
            } else if b1 < b2 {
                (a2.max(b1), a1.min(b2))
            } else {
                (a2.max(b2), a1.min(b1))
            };
            if left >= right {
                return false;
            }
            let pt;
            let discard_left_side;
            let (q1, q1b, q2, q2b) = (self.op[op1].pt, self.op[op1b].pt, self.op[op2].pt, self.op[op2b].pt);
            if q1.x >= left && q1.x <= right {
                pt = q1;
                discard_left_side = q1.x > q1b.x;
            } else if q2.x >= left && q2.x <= right {
                pt = q2;
                discard_left_side = q2.x > q2b.x;
            } else if q1b.x >= left && q1b.x <= right {
                pt = q1b;
                discard_left_side = q1b.x > q1.x;
            } else {
                pt = q2b;
                discard_left_side = q2b.x > q2.x;
            }
            self.joins[ji].op1 = op1;
            self.joins[ji].op2 = op2;
            self.join_horz(op1, op1b, op2, op2b, pt, discard_left_side)
        } else {
            let full = self.use_full_range;
            op1b = self.op[op1].next;
            while self.op[op1b].pt == self.op[op1].pt && op1b != op1 {
                op1b = self.op[op1b].next;
            }
            let reverse1 = self.op[op1b].pt.y > self.op[op1].pt.y || !slopes_eq3(self.op[op1].pt, self.op[op1b].pt, j.off, full);
            if reverse1 {
                op1b = self.op[op1].prev;
                while self.op[op1b].pt == self.op[op1].pt && op1b != op1 {
                    op1b = self.op[op1b].prev;
                }
                if self.op[op1b].pt.y > self.op[op1].pt.y || !slopes_eq3(self.op[op1].pt, self.op[op1b].pt, j.off, full) {
                    return false;
                }
            }
            op2b = self.op[op2].next;
            while self.op[op2b].pt == self.op[op2].pt && op2b != op2 {
                op2b = self.op[op2b].next;
            }
            let reverse2 = self.op[op2b].pt.y > self.op[op2].pt.y || !slopes_eq3(self.op[op2].pt, self.op[op2b].pt, j.off, full);
            if reverse2 {
                op2b = self.op[op2].prev;
                while self.op[op2b].pt == self.op[op2].pt && op2b != op2 {
                    op2b = self.op[op2b].prev;
                }
                if self.op[op2b].pt.y > self.op[op2].pt.y || !slopes_eq3(self.op[op2].pt, self.op[op2b].pt, j.off, full) {
                    return false;
                }
            }
            if op1b == op1 || op2b == op2 || op1b == op2b || (or1 == or2 && reverse1 == reverse2) {
                return false;
            }
            if reverse1 {
                op1b = self.dup_out_pt(op1, false);
                op2b = self.dup_out_pt(op2, true);
                self.op[op1].prev = op2;
                self.op[op2].next = op1;
                self.op[op1b].next = op2b;
                self.op[op2b].prev = op1b;
            } else {
                op1b = self.dup_out_pt(op1, true);
                op2b = self.dup_out_pt(op2, false);
                self.op[op1].next = op2;
                self.op[op2].prev = op1;
                self.op[op1b].prev = op2b;
                self.op[op2b].next = op1b;
            }
            self.joins[ji].op1 = op1;
            self.joins[ji].op2 = op1b;
            true
        }
    }

    fn point_in_polygon_op(&self, pt: P, mut op: usize) -> i32 {
        let mut result = 0;
        let start = op;
        let (ptx, pty) = (pt.x, pt.y);
        let (mut p0x, mut p0y) = (self.op[op].pt.x, self.op[op].pt.y);
        loop {
            op = self.op[op].next;
            let (p1x, p1y) = (self.op[op].pt.x, self.op[op].pt.y);
            if p1y == pty && (p1x == ptx || (p0y == pty && ((p1x > ptx) == (p0x < ptx)))) {
                return -1;
            }
            if (p0y < pty) != (p1y < pty) {
                if p0x >= ptx {
                    if p1x > ptx {
                        result = 1 - result;
                    } else {
                        let d = (p0x - ptx) * (p1y - pty) - (p1x - ptx) * (p0y - pty);
                        if d == 0.0 {
                            return -1;
                        }
                        if (d > 0.0) == (p1y > p0y) {
                            result = 1 - result;
                        }
                    }
                } else if p1x > ptx {
                    let d = (p0x - ptx) * (p1y - pty) - (p1x - ptx) * (p0y - pty);
                    if d == 0.0 {
                        return -1;
                    }
                    if (d > 0.0) == (p1y > p0y) {
                        result = 1 - result;
                    }
                }
            }
            p0x = p1x;
            p0y = p1y;
            if start == op {
                break;
            }
        }
        result
    }

    fn poly2_contains_poly1(&self, o1: usize, o2: usize) -> bool {
        let mut q = o1;
        loop {
            let res = self.point_in_polygon_op(self.op[q].pt, o2);
            if res >= 0 {
                return res > 0;
            }
            q = self.op[q].next;
            if q == o1 {
                break;
            }
        }
        true
    }

    fn join_common_edges(&mut self) {
        // m_UsingPolyTree selalu false di port ini → FixupFirstLefts1/2/3 tidak pernah dipanggil.
        for i in 0..self.joins.len() {
            let j = self.joins[i];
            let or1 = self.get_out_rec(self.op[j.op1].idx);
            let mut or2 = self.get_out_rec(self.op[j.op2].idx);
            if self.polyouts[or1].pts == NIL || self.polyouts[or2].pts == NIL {
                continue;
            }
            if self.polyouts[or1].is_open || self.polyouts[or2].is_open {
                continue;
            }
            let hole_state_rec = if or1 == or2 {
                or1
            } else if self.outrec1_right_of_outrec2(or1, or2) {
                or2
            } else if self.outrec1_right_of_outrec2(or2, or1) {
                or1
            } else {
                self.get_lowermost_rec(or1, or2)
            };
            if !self.join_points(i, or1, or2) {
                continue;
            }
            let j = self.joins[i];
            if or1 == or2 {
                self.polyouts[or1].pts = j.op1;
                self.polyouts[or1].bottom_pt = NIL;
                or2 = self.create_out_rec();
                self.polyouts[or2].pts = j.op2;
                self.update_out_pt_idxs(or2);
                if self.poly2_contains_poly1(self.polyouts[or2].pts, self.polyouts[or1].pts) {
                    self.polyouts[or2].is_hole = !self.polyouts[or1].is_hole;
                    self.polyouts[or2].first_left = or1;
                    if (self.polyouts[or2].is_hole ^ self.reverse_solution) == (self.area_op(self.polyouts[or2].pts) > 0.0) {
                        self.reverse_poly_pt_links(self.polyouts[or2].pts);
                    }
                } else if self.poly2_contains_poly1(self.polyouts[or1].pts, self.polyouts[or2].pts) {
                    self.polyouts[or2].is_hole = self.polyouts[or1].is_hole;
                    self.polyouts[or1].is_hole = !self.polyouts[or2].is_hole;
                    self.polyouts[or2].first_left = self.polyouts[or1].first_left;
                    self.polyouts[or1].first_left = or2;
                    if (self.polyouts[or1].is_hole ^ self.reverse_solution) == (self.area_op(self.polyouts[or1].pts) > 0.0) {
                        self.reverse_poly_pt_links(self.polyouts[or1].pts);
                    }
                } else {
                    self.polyouts[or2].is_hole = self.polyouts[or1].is_hole;
                    self.polyouts[or2].first_left = self.polyouts[or1].first_left;
                }
            } else {
                self.polyouts[or2].pts = NIL;
                self.polyouts[or2].bottom_pt = NIL;
                self.polyouts[or2].idx = self.polyouts[or1].idx;
                self.polyouts[or1].is_hole = self.polyouts[hole_state_rec].is_hole;
                if hole_state_rec == or2 {
                    self.polyouts[or1].first_left = self.polyouts[or2].first_left;
                }
                self.polyouts[or2].first_left = or1;
            }
        }
    }

    fn update_out_pt_idxs(&mut self, or: usize) {
        let start = self.polyouts[or].pts;
        let idx = self.polyouts[or].idx;
        let mut q = start;
        loop {
            self.op[q].idx = idx;
            q = self.op[q].prev;
            if q == start {
                break;
            }
        }
    }

    fn do_simple_polygons(&mut self) {
        let mut i = 0;
        while i < self.polyouts.len() {
            let or = i;
            i += 1;
            let mut op = self.polyouts[or].pts;
            if op == NIL || self.polyouts[or].is_open {
                continue;
            }
            loop {
                let mut op2 = self.op[op].next;
                while op2 != self.polyouts[or].pts {
                    if self.op[op].pt == self.op[op2].pt && self.op[op2].next != op && self.op[op2].prev != op {
                        let op3 = self.op[op].prev;
                        let op4 = self.op[op2].prev;
                        self.op[op].prev = op4;
                        self.op[op4].next = op;
                        self.op[op2].prev = op3;
                        self.op[op3].next = op2;
                        self.polyouts[or].pts = op;
                        let or2 = self.create_out_rec();
                        self.polyouts[or2].pts = op2;
                        self.update_out_pt_idxs(or2);
                        if self.poly2_contains_poly1(self.polyouts[or2].pts, self.polyouts[or].pts) {
                            self.polyouts[or2].is_hole = !self.polyouts[or].is_hole;
                            self.polyouts[or2].first_left = or;
                        } else if self.poly2_contains_poly1(self.polyouts[or].pts, self.polyouts[or2].pts) {
                            self.polyouts[or2].is_hole = self.polyouts[or].is_hole;
                            self.polyouts[or].is_hole = !self.polyouts[or2].is_hole;
                            self.polyouts[or2].first_left = self.polyouts[or].first_left;
                            self.polyouts[or].first_left = or2;
                        } else {
                            self.polyouts[or2].is_hole = self.polyouts[or].is_hole;
                            self.polyouts[or2].first_left = self.polyouts[or].first_left;
                        }
                        op2 = op;
                    }
                    op2 = self.op[op2].next;
                }
                op = self.op[op].next;
                if op == self.polyouts[or].pts {
                    break;
                }
            }
        }
    }

    fn area_op(&self, op: usize) -> f64 {
        if op == NIL {
            return 0.0;
        }
        let first = op;
        let mut q = op;
        let mut a = 0.0;
        loop {
            let pv = self.op[self.op[q].prev].pt;
            let c = self.op[q].pt;
            a += (pv.x + c.x) * (pv.y - c.y);
            q = self.op[q].next;
            if q == first {
                break;
            }
        }
        a * 0.5
    }
}

/// Jalankan `f`; panik (padanan TypeError JS, mis. akses `null.X`) diubah menjadi [`ClipperError`].
fn lindungi<T>(f: impl FnOnce() -> Hasil<T>) -> Hasil<T> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(e) => {
            let m = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_default();
            Err(ClipperError(format!("TypeError (panik internal): {m}")))
        }
    }
}

fn ke_paths(v: Vec<Vec<P>>) -> Paths {
    v.into_iter().map(|pg| pg.iter().map(ke_int).collect()).collect()
}

fn dari_path(pg: &Path) -> Vec<P> {
    pg.iter().map(ke_p).collect()
}

// ---------------------------------------------------------------------------------------------
// API publik: Clipper
// ---------------------------------------------------------------------------------------------

/// `new ClipperLib.Clipper(0)`: tambahkan subject/clip lalu `execute` (sekali pakai per objek, seperti
/// pemakaian di Pit Studio).
pub struct Clipper {
    m: Mesin,
    /// `ReverseSolution` (ioReverseSolution).
    pub reverse_solution: bool,
    /// `StrictlySimple` (ioStrictlySimple).
    pub strictly_simple: bool,
    /// `PreserveCollinear` (ioPreserveCollinear) — berlaku untuk `add_path` berikutnya.
    pub preserve_collinear: bool,
}

impl Default for Clipper {
    fn default() -> Self {
        Self::new()
    }
}

impl Clipper {
    pub fn new() -> Self {
        Clipper { m: Mesin::new(), reverse_solution: false, strictly_simple: false, preserve_collinear: false }
    }

    /// `AddPath(path, polyType, closed)`; `Ok(false)` bila path diabaikan (terlalu sedikit titik/datar).
    pub fn add_path(&mut self, path: &Path, poly_type: PolyType, closed: bool) -> Result<bool, ClipperError> {
        self.m.preserve_collinear = self.preserve_collinear;
        let pg = dari_path(path);
        lindungi(|| self.m.add_path(&pg, poly_type, closed))
    }

    pub fn add_paths(&mut self, paths: &Paths, poly_type: PolyType, closed: bool) -> Result<bool, ClipperError> {
        let mut r = false;
        for pg in paths {
            if self.add_path(pg, poly_type, closed)? {
                r = true;
            }
        }
        Ok(r)
    }

    /// `Execute(clipType, solution, subjFillType, clipFillType)`.
    pub fn execute(mut self, ct: ClipType, subj_fill: PolyFillType, clip_fill: PolyFillType) -> Result<Paths, ClipperError> {
        self.m.reverse_solution = self.reverse_solution;
        self.m.strictly_simple = self.strictly_simple;
        lindungi(|| self.m.execute(ct, subj_fill, clip_fill)).map(ke_paths)
    }
}

/// Operasi boolean sekali jalan: subject & clip tertutup.
pub fn execute(ct: ClipType, subj: &Paths, clip: &Paths, subj_fill: PolyFillType, clip_fill: PolyFillType) -> Result<Paths, ClipperError> {
    let mut c = Clipper::new();
    c.add_paths(subj, PolyType::Subject, true)?;
    c.add_paths(clip, PolyType::Clip, true)?;
    c.execute(ct, subj_fill, clip_fill)
}

/// `Clipper.SimplifyPolygon(poly, fillType)`.
pub fn simplify_polygon(poly: &Path, fill: PolyFillType) -> Result<Paths, ClipperError> {
    let mut c = Clipper::new();
    c.strictly_simple = true;
    c.add_path(poly, PolyType::Subject, true)?;
    c.execute(ClipType::Union, fill, fill)
}

/// `Clipper.SimplifyPolygons(polys, fillType)`.
pub fn simplify_polygons(polys: &Paths, fill: PolyFillType) -> Result<Paths, ClipperError> {
    let mut c = Clipper::new();
    c.strictly_simple = true;
    c.add_paths(polys, PolyType::Subject, true)?;
    c.execute(ClipType::Union, fill, fill)
}

fn area_f(poly: &[P]) -> f64 {
    let cnt = poly.len();
    if cnt < 3 {
        return 0.0;
    }
    let mut a = 0.0;
    let mut j = cnt - 1;
    for i in 0..cnt {
        a += (poly[j].x + poly[i].x) * (poly[j].y - poly[i].y);
        j = i;
    }
    -a * 0.5
}

/// `Clipper.Area(poly)` (positif bila berlawanan arah jarum jam pada sumbu Y ke atas).
pub fn area(poly: &Path) -> f64 {
    area_f(&dari_path(poly))
}

/// `Clipper.Orientation(poly)` = `Area >= 0`.
pub fn orientation(poly: &Path) -> bool {
    area(poly) >= 0.0
}

/// `Clipper.PointInPolygon(pt, path)`: 0 = di luar, 1 = di dalam, −1 = tepat di batas.
pub fn point_in_polygon(pt: IntPoint, path: &Path) -> i32 {
    let pt = ke_p(&pt);
    let path = dari_path(path);
    let cnt = path.len();
    if cnt < 3 {
        return 0;
    }
    let mut result = 0;
    let mut ip = path[0];
    for i in 1..=cnt {
        let ipn = if i == cnt { path[0] } else { path[i] };
        if ipn.y == pt.y && (ipn.x == pt.x || (ip.y == pt.y && ((ipn.x > pt.x) == (ip.x < pt.x)))) {
            return -1;
        }
        if (ip.y < pt.y) != (ipn.y < pt.y) {
            if ip.x >= pt.x {
                if ipn.x > pt.x {
                    result = 1 - result;
                } else {
                    let d = (ip.x - pt.x) * (ipn.y - pt.y) - (ipn.x - pt.x) * (ip.y - pt.y);
                    if d == 0.0 {
                        return -1;
                    } else if (d > 0.0) == (ipn.y > ip.y) {
                        result = 1 - result;
                    }
                }
            } else if ipn.x > pt.x {
                let d = (ip.x - pt.x) * (ipn.y - pt.y) - (ipn.x - pt.x) * (ip.y - pt.y);
                if d == 0.0 {
                    return -1;
                } else if (d > 0.0) == (ipn.y > ip.y) {
                    result = 1 - result;
                }
            }
        }
        ip = ipn;
    }
    result
}

fn distance_from_line_sqrd(pt: P, l1: P, l2: P) -> f64 {
    let a = l1.y - l2.y;
    let b = l2.x - l1.x;
    let mut c = a * l1.x + b * l1.y;
    c = a * pt.x + b * pt.y - c;
    (c * c) / (a * a + b * b)
}

fn slopes_near_collinear(p1: P, p2: P, p3: P, d2: f64) -> bool {
    if (p1.x - p2.x).abs() > (p1.y - p2.y).abs() {
        if (p1.x > p2.x) == (p1.x < p3.x) {
            distance_from_line_sqrd(p1, p2, p3) < d2
        } else if (p2.x > p1.x) == (p2.x < p3.x) {
            distance_from_line_sqrd(p2, p1, p3) < d2
        } else {
            distance_from_line_sqrd(p3, p1, p2) < d2
        }
    } else if (p1.y > p2.y) == (p1.y < p3.y) {
        distance_from_line_sqrd(p1, p2, p3) < d2
    } else if (p2.y > p1.y) == (p2.y < p3.y) {
        distance_from_line_sqrd(p2, p1, p3) < d2
    } else {
        distance_from_line_sqrd(p3, p1, p2) < d2
    }
}

fn points_are_close(a: P, b: P, d2: f64) -> bool {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx) + (dy * dy) <= d2
}

/// `Clipper.CleanPolygon(path, distance)` (JS: jarak bawaan 1.415).
pub fn clean_polygon(path: &Path, distance: f64) -> Path {
    let pts = dari_path(path);
    let mut cnt = pts.len();
    if cnt == 0 {
        return Vec::new();
    }
    let mut next: Vec<usize> = (0..cnt).map(|i| (i + 1) % cnt).collect();
    let mut prev: Vec<usize> = (0..cnt).map(|i| (i + cnt - 1) % cnt).collect();
    let mut idx = vec![0u8; cnt];
    let exclude = |op: usize, next: &mut Vec<usize>, prev: &mut Vec<usize>, idx: &mut Vec<u8>| -> usize {
        let r = prev[op];
        next[r] = next[op];
        prev[next[op]] = r;
        idx[r] = 0;
        r
    };
    let d2 = distance * distance;
    let mut op = 0usize;
    while idx[op] == 0 && next[op] != prev[op] {
        if points_are_close(pts[op], pts[prev[op]], d2) {
            op = exclude(op, &mut next, &mut prev, &mut idx);
            cnt -= 1;
        } else if points_are_close(pts[prev[op]], pts[next[op]], d2) {
            let n = next[op];
            exclude(n, &mut next, &mut prev, &mut idx);
            op = exclude(op, &mut next, &mut prev, &mut idx);
            cnt -= 2;
        } else if slopes_near_collinear(pts[prev[op]], pts[op], pts[next[op]], d2) {
            op = exclude(op, &mut next, &mut prev, &mut idx);
            cnt -= 1;
        } else {
            idx[op] = 1;
            op = next[op];
        }
    }
    if cnt < 3 {
        cnt = 0;
    }
    let mut r = Vec::with_capacity(cnt);
    for _ in 0..cnt {
        r.push(path[op]);
        op = next[op];
    }
    r
}

/// `Clipper.CleanPolygons(polys, distance)`.
pub fn clean_polygons(polys: &Paths, distance: f64) -> Paths {
    polys.iter().map(|p| clean_polygon(p, distance)).collect()
}

// ---------------------------------------------------------------------------------------------
// ClipperOffset
// ---------------------------------------------------------------------------------------------

const TWO_PI: f64 = 6.28318530717959;
const DEF_ARC_TOLERANCE: f64 = 0.25;

struct OffNode {
    poly: Vec<P>,
    jt: JoinType,
    et: EndType,
}

/// `new ClipperLib.ClipperOffset(miterLimit, arcTolerance)`.
pub struct ClipperOffset {
    pub miter_limit: f64,
    pub arc_tolerance: f64,
    nodes: Vec<OffNode>,
    /// `m_lowest`: (indeks node, indeks titik); X = −1 di JS ⇒ `None`.
    lowest: Option<(usize, usize)>,
}

struct Kerja<'a> {
    src: &'a [P],
    dest: Vec<P>,
    normals: Vec<P>,
    delta: f64,
    sin_a: f64,
    sin: f64,
    cos: f64,
    miter_lim: f64,
    steps_per_rad: f64,
}

fn unit_normal(p1: P, p2: P) -> P {
    let mut dx = p2.x - p1.x;
    let mut dy = p2.y - p1.y;
    if dx == 0.0 && dy == 0.0 {
        return p(0.0, 0.0);
    }
    let f = 1.0 / (dx * dx + dy * dy).sqrt();
    dx *= f;
    dy *= f;
    p(dy, -dx)
}

impl Kerja<'_> {
    fn push(&mut self, x: f64, y: f64) {
        self.dest.push(p(round(x), round(y)));
    }

    fn offset_point(&mut self, j: usize, k: usize, jt: JoinType) -> usize {
        let (nj, nk) = (self.normals[j], self.normals[k]);
        let s = self.src[j];
        self.sin_a = nk.x * nj.y - nj.x * nk.y;
        if (self.sin_a * self.delta).abs() < 1.0 {
            let cos_a = nk.x * nj.x + nj.y * nk.y;
            if cos_a > 0.0 {
                self.push(s.x + nk.x * self.delta, s.y + nk.y * self.delta);
                return k;
            }
        } else if self.sin_a > 1.0 {
            self.sin_a = 1.0;
        } else if self.sin_a < -1.0 {
            self.sin_a = -1.0;
        }
        if self.sin_a * self.delta < 0.0 {
            self.push(s.x + nk.x * self.delta, s.y + nk.y * self.delta);
            self.dest.push(s);
            self.push(s.x + nj.x * self.delta, s.y + nj.y * self.delta);
        } else {
            match jt {
                JoinType::Miter => {
                    let r = 1.0 + (nj.x * nk.x + nj.y * nk.y);
                    if r >= self.miter_lim {
                        self.do_miter(j, k, r);
                    } else {
                        self.do_square(j, k);
                    }
                }
                JoinType::Square => self.do_square(j, k),
                JoinType::Round => self.do_round(j, k),
            }
        }
        j
    }

    fn do_square(&mut self, j: usize, k: usize) {
        let (nj, nk) = (self.normals[j], self.normals[k]);
        let s = self.src[j];
        let dx = crate::jsmath::tan(crate::jsmath::atan2(self.sin_a, nk.x * nj.x + nk.y * nj.y) / 4.0);
        self.push(s.x + self.delta * (nk.x - nk.y * dx), s.y + self.delta * (nk.y + nk.x * dx));
        self.push(s.x + self.delta * (nj.x + nj.y * dx), s.y + self.delta * (nj.y - nj.x * dx));
    }

    fn do_miter(&mut self, j: usize, k: usize, r: f64) {
        let (nj, nk) = (self.normals[j], self.normals[k]);
        let s = self.src[j];
        let q = self.delta / r;
        self.push(s.x + (nk.x + nj.x) * q, s.y + (nk.y + nj.y) * q);
    }

    fn do_round(&mut self, j: usize, k: usize) {
        let (nj, nk) = (self.normals[j], self.normals[k]);
        let s = self.src[j];
        let a = crate::jsmath::atan2(self.sin_a, nk.x * nj.x + nk.y * nj.y);
        let steps = to_i32(round(self.steps_per_rad * a.abs())).max(1);
        let (mut x, mut y) = (nk.x, nk.y);
        for _ in 0..steps {
            self.push(s.x + x * self.delta, s.y + y * self.delta);
            let x2 = x;
            x = x * self.cos - self.sin * y;
            y = x2 * self.sin + y * self.cos;
        }
        self.push(s.x + nj.x * self.delta, s.y + nj.y * self.delta);
    }
}

impl ClipperOffset {
    /// JS: miterLimit bawaan 2, arcTolerance bawaan 0.25.
    pub fn new(miter_limit: f64, arc_tolerance: f64) -> Self {
        ClipperOffset { miter_limit, arc_tolerance, nodes: Vec::new(), lowest: None }
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.lowest = None;
    }

    pub fn add_path(&mut self, path: &Path, jt: JoinType, et: EndType) {
        let path = dari_path(path);
        if path.is_empty() {
            return;
        }
        let mut high_i = path.len() - 1;
        if et == EndType::ClosedLine || et == EndType::ClosedPolygon {
            while high_i > 0 && path[0] == path[high_i] {
                high_i -= 1;
            }
        }
        let mut poly = Vec::with_capacity(high_i + 1);
        poly.push(path[0]);
        let (mut j, mut k) = (0usize, 0usize);
        for q in &path[1..=high_i] {
            if poly[j] != *q {
                j += 1;
                poly.push(*q);
                if q.y > poly[k].y || (q.y == poly[k].y && q.x < poly[k].x) {
                    k = j;
                }
            }
        }
        if et == EndType::ClosedPolygon && j < 2 {
            return;
        }
        self.nodes.push(OffNode { poly, jt, et });
        if et != EndType::ClosedPolygon {
            return;
        }
        let ni = self.nodes.len() - 1;
        match self.lowest {
            None => self.lowest = Some((ni, k)),
            Some((lx, ly)) => {
                let ip = self.nodes[lx].poly[ly];
                let q = self.nodes[ni].poly[k];
                if q.y > ip.y || (q.y == ip.y && q.x < ip.x) {
                    self.lowest = Some((ni, k));
                }
            }
        }
    }

    pub fn add_paths(&mut self, paths: &Paths, jt: JoinType, et: EndType) {
        for pg in paths {
            self.add_path(pg, jt, et);
        }
    }

    fn fix_orientations(&mut self) {
        let balik = match self.lowest {
            Some((lx, _)) => area_f(&self.nodes[lx].poly) < 0.0,
            None => false,
        };
        for n in &mut self.nodes {
            let ori = area_f(&n.poly) >= 0.0;
            let r = if balik { n.et == EndType::ClosedPolygon || (n.et == EndType::ClosedLine && ori) } else { n.et == EndType::ClosedLine && !ori };
            if r {
                n.poly.reverse();
            }
        }
    }

    fn do_offset(&self, delta: f64) -> Vec<Vec<P>> {
        let mut dest_polys: Vec<Vec<P>> = Vec::new();
        if delta > -1e-20 && delta < 1e-20 {
            for n in &self.nodes {
                if n.et == EndType::ClosedPolygon {
                    dest_polys.push(n.poly.clone());
                }
            }
            return dest_polys;
        }
        let miter_lim = if self.miter_limit > 2.0 { 2.0 / (self.miter_limit * self.miter_limit) } else { 0.5 };
        let y = if self.arc_tolerance <= 0.0 {
            DEF_ARC_TOLERANCE
        } else if self.arc_tolerance > delta.abs() * DEF_ARC_TOLERANCE {
            delta.abs() * DEF_ARC_TOLERANCE
        } else {
            self.arc_tolerance
        };
        let steps = 3.14159265358979 / crate::jsmath::acos(1.0 - y / delta.abs());
        let mut sin = crate::jsmath::sin(TWO_PI / steps);
        let cos = crate::jsmath::cos(TWO_PI / steps);
        let steps_per_rad = steps / TWO_PI;
        if delta < 0.0 {
            sin = -sin;
        }
        for node in &self.nodes {
            let src = &node.poly[..];
            let len = src.len();
            if len == 0 || (delta <= 0.0 && (len < 3 || node.et != EndType::ClosedPolygon)) {
                continue;
            }
            let mut w = Kerja { src, dest: Vec::new(), normals: Vec::with_capacity(len), delta, sin_a: 0.0, sin, cos, miter_lim, steps_per_rad };
            if len == 1 {
                if node.jt == JoinType::Round {
                    let (mut x, mut yy) = (1.0f64, 0.0f64);
                    let mut j = 1.0f64;
                    while j <= steps {
                        w.push(src[0].x + x * delta, src[0].y + yy * delta);
                        let x2 = x;
                        x = x * w.cos - w.sin * yy;
                        yy = x2 * w.sin + yy * w.cos;
                        j += 1.0;
                    }
                } else {
                    let (mut x, mut yy) = (-1.0f64, -1.0f64);
                    for _ in 0..4 {
                        w.push(src[0].x + x * delta, src[0].y + yy * delta);
                        if x < 0.0 {
                            x = 1.0;
                        } else if yy < 0.0 {
                            yy = 1.0;
                        } else {
                            x = -1.0;
                        }
                    }
                }
                dest_polys.push(w.dest);
                continue;
            }
            for j in 0..len - 1 {
                w.normals.push(unit_normal(src[j], src[j + 1]));
            }
            if node.et == EndType::ClosedLine || node.et == EndType::ClosedPolygon {
                w.normals.push(unit_normal(src[len - 1], src[0]));
            } else {
                let n = w.normals[len - 2];
                w.normals.push(n);
            }
            if node.et == EndType::ClosedPolygon {
                let mut k = len - 1;
                for j in 0..len {
                    k = w.offset_point(j, k, node.jt);
                }
                dest_polys.push(std::mem::take(&mut w.dest));
            } else if node.et == EndType::ClosedLine {
                let mut k = len - 1;
                for j in 0..len {
                    k = w.offset_point(j, k, node.jt);
                }
                dest_polys.push(std::mem::take(&mut w.dest));
                let n = w.normals[len - 1];
                for j in (1..len).rev() {
                    w.normals[j] = p(-w.normals[j - 1].x, -w.normals[j - 1].y);
                }
                w.normals[0] = p(-n.x, -n.y);
                k = 0;
                for j in (0..len).rev() {
                    k = w.offset_point(j, k, node.jt);
                }
                dest_polys.push(std::mem::take(&mut w.dest));
            } else {
                let mut k = 0;
                for j in 1..len - 1 {
                    k = w.offset_point(j, k, node.jt);
                }
                if node.et == EndType::OpenButt {
                    let j = len - 1;
                    let (s, n) = (src[j], w.normals[j]);
                    w.push(s.x + n.x * delta, s.y + n.y * delta);
                    w.push(s.x - n.x * delta, s.y - n.y * delta);
                } else {
                    let j = len - 1;
                    k = len - 2;
                    w.sin_a = 0.0;
                    w.normals[j] = p(-w.normals[j].x, -w.normals[j].y);
                    if node.et == EndType::OpenSquare {
                        w.do_square(j, k);
                    } else {
                        w.do_round(j, k);
                    }
                }
                for j in (1..len).rev() {
                    w.normals[j] = p(-w.normals[j - 1].x, -w.normals[j - 1].y);
                }
                w.normals[0] = p(-w.normals[1].x, -w.normals[1].y);
                k = len - 1;
                let mut j = k as isize - 1;
                while j > 0 {
                    k = w.offset_point(j as usize, k, node.jt);
                    j -= 1;
                }
                if node.et == EndType::OpenButt {
                    let (s, n) = (src[0], w.normals[0]);
                    w.push(s.x - n.x * delta, s.y - n.y * delta);
                    w.push(s.x + n.x * delta, s.y + n.y * delta);
                } else {
                    w.sin_a = 0.0;
                    if node.et == EndType::OpenSquare {
                        w.do_square(0, 1);
                    } else {
                        w.do_round(0, 1);
                    }
                }
                dest_polys.push(std::mem::take(&mut w.dest));
            }
        }
        dest_polys
    }

    /// `Execute(solution, delta)` (keluaran Paths). Seperti JS, orientasi path tertutup yang disimpan
    /// dapat dibalik (FixOrientations) pada panggilan pertama.
    pub fn execute(&mut self, delta: f64) -> Result<Paths, ClipperError> {
        lindungi(|| {
            self.fix_orientations();
            let dest = self.do_offset(delta);
            let mut c = Mesin::new();
            c.add_paths(&dest, PolyType::Subject, true)?;
            if delta > 0.0 {
                c.execute(ClipType::Union, PolyFillType::Positive, PolyFillType::Positive)
            } else {
                // GetBounds
                let mut i = 0;
                while i < dest.len() && dest[i].is_empty() {
                    i += 1;
                }
                let (mut l, mut t, mut r, mut b) = (0.0, 0.0, 0.0, 0.0);
                if i < dest.len() {
                    l = dest[i][0].x;
                    r = l;
                    t = dest[i][0].y;
                    b = t;
                    for pg in &dest[i..] {
                        for q in pg {
                            if q.x < l {
                                l = q.x;
                            } else if q.x > r {
                                r = q.x;
                            }
                            if q.y < t {
                                t = q.y;
                            } else if q.y > b {
                                b = q.y;
                            }
                        }
                    }
                }
                let outer = [p(l - 10.0, b + 10.0), p(r + 10.0, b + 10.0), p(r + 10.0, t - 10.0), p(l - 10.0, t - 10.0)];
                c.add_path(&outer, PolyType::Subject, true)?;
                c.reverse_solution = true;
                let mut sol = c.execute(ClipType::Union, PolyFillType::Negative, PolyFillType::Negative)?;
                if !sol.is_empty() {
                    sol.remove(0);
                }
                Ok(sol)
            }
        })
        .map(ke_paths)
    }
}

// ---------------------------------------------------------------------------------------------
// ClipperLib.JS.Lighten
// ---------------------------------------------------------------------------------------------

/// Inti Lighten untuk satu path (tak kosong); `None` bila hasil ≤ 2 titik.
fn lighten_satu(poly_in: &Path, tol_sq: f64) -> Option<Path> {
    let mut poly: Vec<IntPoint> = poly_in.clone();
    let mut poly2: Vec<IntPoint>;
    let mut k = 0;
    loop {
        poly2 = Vec::new();
        let mut plen = poly.len();
        let addlast = if poly[plen - 1] != poly[0] {
            poly.push(poly[0]);
            plen = poly.len();
            true
        } else {
            false
        };
        let mut rem = vec![false; plen];
        let mut ada = false;
        let mut j = 0usize;
        while j + 2 < plen {
            let (a, pp, b) = (ke_p(&poly[j]), ke_p(&poly[j + 1]), ke_p(&poly[j + 2]));
            let mut ax = a.x;
            let mut ay = a.y;
            let mut bxax = b.x - ax;
            let mut byay = b.y - ay;
            if bxax != 0.0 || byay != 0.0 {
                let l = ((pp.x - ax) * bxax + (pp.y - ay) * byay) / (bxax * bxax + byay * byay);
                if l > 1.0 {
                    ax = b.x;
                    ay = b.y;
                } else if l > 0.0 {
                    ax += bxax * l;
                    ay += byay * l;
                }
            }
            bxax = pp.x - ax;
            byay = pp.y - ay;
            let d = bxax * bxax + byay * byay;
            if d <= tol_sq {
                rem[j + 1] = true;
                ada = true;
                j += 1;
            }
            j += 1;
        }
        poly2.push(poly[0]);
        for (j, q) in poly.iter().enumerate().take(plen - 1).skip(1) {
            if !rem[j] {
                poly2.push(*q);
            }
        }
        poly2.push(poly[plen - 1]);
        if addlast {
            poly.pop();
        }
        k += 1;
        if !ada || k >= 1_000_000 {
            break;
        }
        poly = poly2.clone();
    }
    let n = poly2.len();
    if poly2[n - 1] == poly2[0] {
        poly2.pop();
    }
    (poly2.len() > 2).then_some(poly2)
}

/// `ClipperLib.JS.Lighten(path, tolerance)` untuk satu path: hapus titik yang jaraknya ke segmen
/// tetangganya ≤ toleransi. Hasil kosong bila tersisa ≤ 2 titik.
pub fn js_lighten(path: &Path, tolerance: f64) -> Path {
    if path.is_empty() || tolerance < 0.0 {
        return path.clone();
    }
    lighten_satu(path, tolerance * tolerance).unwrap_or_default()
}

/// `ClipperLib.JS.Lighten(paths, tolerance)` untuk banyak path (path ≤ 2 titik dibuang).
pub fn js_lighten_paths(paths: &Paths, tolerance: f64) -> Paths {
    if paths.is_empty() || (paths.len() == 1 && paths[0].is_empty()) || tolerance < 0.0 {
        return paths.clone();
    }
    let tsq = tolerance * tolerance;
    paths.iter().filter(|p| !p.is_empty()).filter_map(|p| lighten_satu(p, tsq)).collect()
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn jsbn_kecil_tepat() {
        // untuk |x| < 2^28 JSBN benar → kesamaan produk harus sama dengan aritmetika eksak
        let v = [0.0, 1.0, -1.0, 2.0, -2.0, 12345.0, -98765.0, 268435455.0, -268435455.0, 16384.0, -16385.0, 7.0, 3.0];
        for &a in &v {
            for &b in &v {
                for &c in &v {
                    for &d in &v {
                        let eks = (a as i128) * (b as i128) == (c as i128) * (d as i128);
                        assert_eq!(jsbn::kali_sama(a, b, c, d), eks, "{a} {b} {c} {d}");
                    }
                }
            }
        }
    }

    #[test]
    fn round_js() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -3.0);
        assert_eq!(round(0.49999999999999994), 1.0);
        assert_eq!(round(-0.3), 0.0);
        assert_eq!(to_i32(4294967296.0 + 5.0), 5);
        assert_eq!(to_i32(-1.5), -1);
        assert_eq!(to_i32(2147483648.0), -2147483648);
    }

    #[test]
    fn kotak_union() {
        let a = vec![IntPoint::new(0, 0), IntPoint::new(10, 0), IntPoint::new(10, 10), IntPoint::new(0, 10)];
        let b = vec![IntPoint::new(5, 5), IntPoint::new(15, 5), IntPoint::new(15, 15), IntPoint::new(5, 15)];
        let r = execute(ClipType::Union, &vec![a], &vec![b], PolyFillType::NonZero, PolyFillType::NonZero).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(area(&r[0]), 175.0);
    }
}
