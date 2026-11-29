//! Right to left (`pav_core::lines::rtl()`: Arabic, Urdu and the test language `ar-XB`): the
//! kit's screens mirror.
//!
//! egui can't mirror a painter (a `TSTransform` has no negative scale), so the layout code stays
//! as it is and the shapes a screen painted are turned round afterwards, in place:
//! [`mirrored`] reflects every point, rect and clip rect about the screen's centre line. Text
//! keeps its letters (`t!` already lays a right-to-left line out for egui's shaper): only its box
//! moves, and a wrapped block's rows are right-aligned. A left-aligned label so ends up
//! right-aligned, a column on the left moves to the right, a slider fills from the right and an
//! arrow that pointed left points right.
//!
//! What keeps its own orientation inside a mirrored screen is painted in [`unmirrored`]: button
//! glyphs, the map, the ship's rose, logos, ticks. The world (markers, the compass, the wheel and
//! the game's own rows of choices) is never mirrored: its order belongs to the game.
//!
//! Left to right nothing here does anything, so the output is exactly what it was.

use std::cell::Cell;
use std::sync::Arc;

use egui::epaint::{ClippedShape, CornerRadius, Galley, Shape};
use egui::layers::ShapeIdx;
use egui::{Painter, Pos2, Rect, pos2};

use crate::input::Nav;

thread_local! {
    /// Shapes painted now will be mirrored when the enclosing [`mirrored`] scope ends.
    static MIRRORING: Cell<bool> = const { Cell::new(false) };
}

/// The language in use is written right to left.
pub fn on() -> bool {
    pav_core::lines::rtl()
}

/// Inside a [`mirrored`] scope: what is painted now will be turned round.
pub fn mirroring() -> bool {
    MIRRORING.with(Cell::get)
}

struct Flag(bool);

impl Flag {
    fn set(v: bool) -> Flag {
        Flag(MIRRORING.with(|m| m.replace(v)))
    }
}

impl Drop for Flag {
    fn drop(&mut self) {
        MIRRORING.with(|m| m.set(self.0));
    }
}

/// Paints `f` mirrored about `screen`'s vertical centre line in a right-to-left language (as it
/// is otherwise, and inside another mirrored scope, which mirrors it already).
pub fn mirrored<R>(p: &Painter, screen: Rect, f: impl FnOnce() -> R) -> R {
    if mirroring() || !on() {
        return f();
    }
    let start = next_idx(p);
    let r = {
        let _flag = Flag::set(true);
        f()
    };
    mirror_range(p, start, screen.left() + screen.right(), true);
    r
}

/// Paints `f` with its own orientation inside a mirrored scope: turned round about `x` first, so
/// the scope's mirror only moves it (button glyphs, the map, the ship's rose). Outside a mirrored
/// scope, as it is.
pub fn unmirrored<R>(p: &Painter, x: f32, f: impl FnOnce() -> R) -> R {
    if !mirroring() {
        return f();
    }
    let start = next_idx(p);
    let r = {
        let _flag = Flag::set(false);
        f()
    };
    mirror_range(p, start, 2.0 * x, false);
    r
}

/// A point mirrored about `screen` in a right-to-left language (hit boxes, the ☰ button).
pub fn pos(screen: Rect, p: Pos2) -> Pos2 {
    if on() { pos2(screen.left() + screen.right() - p.x, p.y) } else { p }
}

/// A rect mirrored about `screen` in a right-to-left language.
pub fn rect(screen: Rect, r: Rect) -> Rect {
    if on() { flip_rect(r, screen.left() + screen.right()) } else { r }
}

/// A menu press as the player means it on a mirrored screen: left and right swap, so a press
/// moves a slider, a picker or the pages the way the arrows on screen point.
pub fn nav(n: Nav) -> Nav {
    match n {
        Nav::Left if on() => Nav::Right,
        Nav::Right if on() => Nav::Left,
        n => n,
    }
}

fn next_idx(p: &Painter) -> usize {
    let layer = p.layer_id();
    p.ctx().graphics(|g| g.get(layer).map(|l| l.next_idx().0).unwrap_or(0))
}

/// Mirrors the shapes painted on `p`'s layer from `start` on about the line `x = sum / 2`.
fn mirror_range(p: &Painter, start: usize, sum: f32, align_rows: bool) {
    let layer = p.layer_id();
    p.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        let end = list.next_idx().0;
        for i in start..end {
            list.mutate_shape(ShapeIdx(i), |c: &mut ClippedShape| {
                c.clip_rect = flip_rect(c.clip_rect, sum);
                flip_shape(&mut c.shape, sum, align_rows);
            });
        }
    });
}

fn fx(x: f32, sum: f32) -> f32 {
    sum - x
}

fn fp(p: &mut Pos2, sum: f32) {
    p.x = fx(p.x, sum);
}

/// (The everything clip rect, -inf..inf, stays everything.)
fn flip_rect(r: Rect, sum: f32) -> Rect {
    Rect::from_min_max(pos2(fx(r.max.x, sum), r.min.y), pos2(fx(r.min.x, sum), r.max.y))
}

fn flip_shape(s: &mut Shape, sum: f32, align_rows: bool) {
    match s {
        Shape::Noop | Shape::Callback(_) => {}
        Shape::Vec(v) => {
            for s in v {
                flip_shape(s, sum, align_rows);
            }
        }
        Shape::Circle(c) => fp(&mut c.center, sum),
        Shape::Ellipse(e) => fp(&mut e.center, sum),
        Shape::LineSegment { points, .. } => {
            for p in points {
                fp(p, sum);
            }
        }
        Shape::Path(path) => {
            for p in &mut path.points {
                fp(p, sum);
            }
            // Keep the winding, so fills feather outward as before.
            path.points.reverse();
        }
        Shape::Rect(r) => {
            r.rect = flip_rect(r.rect, sum);
            let c = r.corner_radius;
            r.corner_radius = CornerRadius { nw: c.ne, ne: c.nw, sw: c.se, se: c.sw };
        }
        Shape::Text(t) => {
            let g = &t.galley;
            // The text's box moves; its letters stay as they read.
            t.pos.x = fx(t.pos.x + g.rect.max.x, sum) - g.rect.min.x;
            t.angle = -t.angle;
            if align_rows && let Some(r) = right_aligned(g) {
                t.galley = Arc::new(r);
            }
        }
        Shape::Mesh(m) => {
            let m = Arc::make_mut(m);
            for v in &mut m.vertices {
                fp(&mut v.pos, sum);
            }
        }
        Shape::QuadraticBezier(b) => {
            for p in &mut b.points {
                fp(p, sum);
            }
        }
        Shape::CubicBezier(b) => {
            for p in &mut b.points {
                fp(p, sum);
            }
        }
    }
}

/// A wrapped, left-aligned block with its rows right-aligned instead (None: nothing to move).
fn right_aligned(g: &Galley) -> Option<Galley> {
    if g.rows.len() < 2 || g.job.halign != egui::Align::LEFT {
        return None;
    }
    let right = g.rect.max.x;
    let mut out = g.clone();
    for row in &mut out.rows {
        let w = row.rect().max.x;
        row.pos.x += right - w;
    }
    Some(out)
}
