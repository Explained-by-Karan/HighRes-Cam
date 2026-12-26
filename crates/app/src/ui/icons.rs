//! Custom vector icons drawn with `egui::Painter` primitives, keeping zero extra dependencies.

#![expect(
    clippy::suboptimal_flops,
    reason = "vector icon coordinates stay clearer without mul_add"
)]

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Icon {
    Camera,
    LiveDot,
    Gear,
    Sparkles,
    Shield,
    Sliders,
    Crop,
    Sun,
    Droplet,
    Target,
    Pulse,
    Monitor,
    Compare,
    Mirror,
    Flip,
    Grid,
    AutoFrame,
}

pub(super) fn draw(p: &Painter, icon: Icon, center: Pos2, size: f32, colour: Color32) {
    let r = size * 0.5;
    let stroke = Stroke::new((size * 0.1).clamp(1.1, 1.8), colour);
    match icon {
        Icon::Camera => draw_camera(p, center, r, stroke, colour),
        Icon::LiveDot => draw_live_dot(p, center, r, colour),
        Icon::Gear => draw_gear(p, center, r, stroke),
        Icon::Sparkles => draw_sparkles(p, center, r, colour),
        Icon::Shield => draw_shield(p, center, r, stroke),
        Icon::Sliders => draw_sliders(p, center, r, stroke, colour),
        Icon::Crop => draw_crop(p, center, r, stroke),
        Icon::Sun => draw_sun(p, center, r, stroke),
        Icon::Droplet => draw_droplet(p, center, r, stroke),
        Icon::Target => draw_target(p, center, r, stroke, colour),
        Icon::Pulse => draw_pulse(p, center, r, stroke),
        Icon::Monitor => draw_monitor(p, center, r, stroke),
        Icon::Compare => draw_compare(p, center, r, stroke, colour),
        Icon::Mirror => draw_mirror(p, center, r, stroke, colour),
        Icon::Flip => draw_flip(p, center, r, stroke, colour),
        Icon::Grid => draw_grid(p, center, r, stroke),
        Icon::AutoFrame => draw_auto_frame(p, center, r, stroke, colour),
    }
}

fn draw_camera(p: &Painter, c: Pos2, r: f32, stroke: Stroke, colour: Color32) {
    let body = Rect::from_center_size(c + Vec2::new(-r * 0.15, 0.0), Vec2::new(r * 1.25, r * 0.95));
    p.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Middle);
    p.circle_stroke(body.center(), r * 0.24, stroke);
    let lens = vec![
        Pos2::new(body.right() + r * 0.08, c.y - r * 0.16),
        Pos2::new(c.x + r * 0.92, c.y - r * 0.38),
        Pos2::new(c.x + r * 0.92, c.y + r * 0.38),
        Pos2::new(body.right() + r * 0.08, c.y + r * 0.16),
    ];
    p.add(Shape::convex_polygon(lens, colour, Stroke::NONE));
}

fn draw_live_dot(p: &Painter, c: Pos2, r: f32, colour: Color32) {
    p.circle_filled(c, r * 0.9, colour.gamma_multiply(0.24));
    p.circle_filled(c, r * 0.48, colour);
}

fn draw_gear(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    p.circle_stroke(c, r * 0.48, stroke);
    p.circle_stroke(c, r * 0.18, stroke);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(a.cos(), a.sin());
        p.line_segment([c + dir * (r * 0.56), c + dir * (r * 0.88)], stroke);
    }
}

fn draw_sparkles(p: &Painter, c: Pos2, r: f32, colour: Color32) {
    let star = |center: Pos2, rad: f32| {
        let inner = rad * 0.32;
        let pts = vec![
            center + Vec2::new(0.0, -rad),
            center + Vec2::new(inner, -inner),
            center + Vec2::new(rad, 0.0),
            center + Vec2::new(inner, inner),
            center + Vec2::new(0.0, rad),
            center + Vec2::new(-inner, inner),
            center + Vec2::new(-rad, 0.0),
            center + Vec2::new(-inner, -inner),
        ];
        p.add(Shape::closed_line(pts, Stroke::new(1.2, colour)));
    };
    star(c + Vec2::new(-r * 0.18, r * 0.08), r * 0.65);
    p.circle_filled(c + Vec2::new(r * 0.58, -r * 0.52), r * 0.18, colour);
}

fn draw_shield(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    let pts = vec![
        c + Vec2::new(0.0, -r * 0.85),
        c + Vec2::new(r * 0.68, -r * 0.45),
        c + Vec2::new(r * 0.55, r * 0.35),
        c + Vec2::new(0.0, r * 0.88),
        c + Vec2::new(-r * 0.55, r * 0.35),
        c + Vec2::new(-r * 0.68, -r * 0.45),
    ];
    p.add(Shape::closed_line(pts, stroke));
}

fn draw_sliders(p: &Painter, c: Pos2, r: f32, stroke: Stroke, colour: Color32) {
    for (dy, kx) in [(-0.52, -0.25), (0.0, 0.3), (0.52, -0.1)] {
        let y = c.y + r * dy;
        p.line_segment([Pos2::new(c.x - r * 0.82, y), Pos2::new(c.x + r * 0.82, y)], stroke);
        p.circle_filled(Pos2::new(c.x + r * kx, y), r * 0.22, colour);
    }
}

fn draw_crop(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    let inner = r * 0.45;
    let outer = r * 0.85;
    p.line_segment([c + Vec2::new(-inner, -outer), c + Vec2::new(-inner, inner)], stroke);
    p.line_segment([c + Vec2::new(-inner, inner), c + Vec2::new(outer, inner)], stroke);
    p.line_segment([c + Vec2::new(-outer, -inner), c + Vec2::new(inner, -inner)], stroke);
    p.line_segment([c + Vec2::new(inner, -inner), c + Vec2::new(inner, outer)], stroke);
}

fn draw_sun(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    p.circle_stroke(c, r * 0.36, stroke);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(a.cos(), a.sin());
        p.line_segment([c + dir * (r * 0.58), c + dir * (r * 0.88)], stroke);
    }
}

fn draw_droplet(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    let pts = vec![
        c + Vec2::new(0.0, -r * 0.85),
        c + Vec2::new(r * 0.58, r * 0.15),
        c + Vec2::new(r * 0.42, r * 0.68),
        c + Vec2::new(0.0, r * 0.85),
        c + Vec2::new(-r * 0.42, r * 0.68),
        c + Vec2::new(-r * 0.58, r * 0.15),
    ];
    p.add(Shape::closed_line(pts, stroke));
}

fn draw_target(p: &Painter, c: Pos2, r: f32, stroke: Stroke, colour: Color32) {
    p.circle_stroke(c, r * 0.62, stroke);
    p.circle_filled(c, r * 0.18, colour);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let dir = Vec2::new(dx, dy);
        p.line_segment([c + dir * (r * 0.5), c + dir * (r * 0.9)], stroke);
    }
}

fn draw_pulse(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    let pts = [
        c + Vec2::new(-r * 0.9, 0.0),
        c + Vec2::new(-r * 0.45, 0.0),
        c + Vec2::new(-r * 0.2, -r * 0.68),
        c + Vec2::new(r * 0.18, r * 0.62),
        c + Vec2::new(r * 0.45, 0.0),
        c + Vec2::new(r * 0.9, 0.0),
    ];
    for pair in pts.array_windows::<2>() {
        p.line_segment(*pair, stroke);
    }
}

fn draw_monitor(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    let screen = Rect::from_center_size(c + Vec2::new(0.0, -r * 0.15), Vec2::new(r * 1.65, r * 1.1));
    p.rect_stroke(screen, CornerRadius::same(2), stroke, StrokeKind::Middle);
    p.line_segment(
        [
            Pos2::new(c.x, screen.bottom()),
            Pos2::new(c.x, c.y + r * 0.78),
        ],
        stroke,
    );
    p.line_segment(
        [
            Pos2::new(c.x - r * 0.45, c.y + r * 0.78),
            Pos2::new(c.x + r * 0.45, c.y + r * 0.78),
        ],
        stroke,
    );
}

fn draw_compare(p: &Painter, c: Pos2, r: f32, stroke: Stroke, colour: Color32) {
    let frame = Rect::from_center_size(c, Vec2::new(r * 1.6, r * 1.2));
    p.rect_stroke(frame, CornerRadius::same(2), stroke, StrokeKind::Middle);
    let left_half = Rect::from_min_max(frame.min, Pos2::new(c.x, frame.bottom()));
    p.rect_filled(left_half, CornerRadius::same(1), colour.gamma_multiply(0.32));
    p.line_segment(
        [
            Pos2::new(c.x, frame.top() - r * 0.18),
            Pos2::new(c.x, frame.bottom() + r * 0.18),
        ],
        stroke,
    );
}

fn draw_mirror(p: &Painter, c: Pos2, r: f32, stroke: Stroke, colour: Color32) {
    p.line_segment([c + Vec2::new(0.0, -r * 0.8), c + Vec2::new(0.0, r * 0.8)], stroke);
    let left = vec![
        c + Vec2::new(-r * 0.25, -r * 0.45),
        c + Vec2::new(-r * 0.82, 0.0),
        c + Vec2::new(-r * 0.25, r * 0.45),
    ];
    let right = vec![
        c + Vec2::new(r * 0.25, -r * 0.45),
        c + Vec2::new(r * 0.82, 0.0),
        c + Vec2::new(r * 0.25, r * 0.45),
    ];
    p.add(Shape::convex_polygon(left, colour, Stroke::NONE));
    p.add(Shape::closed_line(right, stroke));
}

fn draw_flip(p: &Painter, c: Pos2, r: f32, stroke: Stroke, colour: Color32) {
    p.line_segment([c + Vec2::new(-r * 0.8, 0.0), c + Vec2::new(r * 0.8, 0.0)], stroke);
    let top = vec![
        c + Vec2::new(-r * 0.45, -r * 0.25),
        c + Vec2::new(0.0, -r * 0.82),
        c + Vec2::new(r * 0.45, -r * 0.25),
    ];
    let bottom = vec![
        c + Vec2::new(-r * 0.45, r * 0.25),
        c + Vec2::new(0.0, r * 0.82),
        c + Vec2::new(r * 0.45, r * 0.25),
    ];
    p.add(Shape::convex_polygon(top, colour, Stroke::NONE));
    p.add(Shape::closed_line(bottom, stroke));
}

fn draw_grid(p: &Painter, c: Pos2, r: f32, stroke: Stroke) {
    let box_rect = Rect::from_center_size(c, Vec2::splat(r * 1.55));
    p.rect_stroke(box_rect, CornerRadius::same(2), stroke, StrokeKind::Middle);
    for frac in [1.0 / 3.0, 2.0 / 3.0] {
        let px = box_rect.left() + box_rect.width() * frac;
        let py = box_rect.top() + box_rect.height() * frac;
        p.line_segment(
            [Pos2::new(px, box_rect.top()), Pos2::new(px, box_rect.bottom())],
            stroke,
        );
        p.line_segment(
            [Pos2::new(box_rect.left(), py), Pos2::new(box_rect.right(), py)],
            stroke,
        );
    }
}

fn draw_auto_frame(p: &Painter, c: Pos2, r: f32, stroke: Stroke, colour: Color32) {
    let b = r * 0.78;
    let arm = r * 0.36;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let corner = c + Vec2::new(sx * b, sy * b);
        p.line_segment([corner, corner + Vec2::new(-sx * arm, 0.0)], stroke);
        p.line_segment([corner, corner + Vec2::new(0.0, -sy * arm)], stroke);
    }
    p.circle_filled(c + Vec2::new(0.0, -r * 0.14), r * 0.22, colour);
    p.line_segment(
        [c + Vec2::new(-r * 0.34, r * 0.38), c + Vec2::new(r * 0.34, r * 0.38)],
        stroke,
    );
}
