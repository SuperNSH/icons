use std::fmt::Write as _;

use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::simplify::SimplifyShape;
use i_overlay::float::single::SingleFloatOverlay;
use usvg::tiny_skia_path as skia;

use crate::motion::number;

type Point = [f32; 2];
type Contours = Vec<Vec<Point>>;
type Shapes = Vec<Contours>;

const SENTINELS: [(u8, u8, u8); 3] = [(0x01, 0xfe, 0x7c), (0xfd, 0x02, 0x9b), (0x7d, 0x03, 0xfc)];
const BANDS: usize = 32;
const MAX_POINTS: usize = 1 << 18;

pub(crate) fn needs_bake(markup: &str) -> bool {
    markup.contains("<mask") || markup.contains(r#"stop-color="currentColor""#)
}

pub(crate) fn bake(markup: &str, vector_only: bool) -> Option<String> {
    let (r, g, b) = SENTINELS
        .into_iter()
        .find(|(r, g, b)| !markup.contains(&format!("#{r:02x}{g:02x}{b:02x}")))?;
    let text = markup.replacen(
        "<svg",
        &format!(r##"<svg color="#{r:02x}{g:02x}{b:02x}""##),
        1,
    );
    let tree = usvg::Tree::from_str(
        &text,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .ok()?;
    let (width, height) = (tree.size().width(), tree.size().height());
    let mut baker = Baker {
        gradients: Vec::new(),
        current: usvg::Color::new_rgb(r, g, b),
        tolerance: width.max(height) / 1500.0,
        reach: width.max(height),
        vector_only,
        points: 0,
    };
    let mut paints = Vec::new();
    baker.group(tree.root(), skia::Transform::identity(), 1.0, &mut paints)?;
    Some(document(width, height, &paints, &baker.gradients))
}

#[derive(Clone, Copy, PartialEq)]
enum Ink {
    Current,
    Rgb(u8, u8, u8),
    Gradient(usize),
}

struct Paint {
    shape: Shapes,
    ink: Ink,
    alpha: f32,
}

struct Baker {
    current: usvg::Color,
    tolerance: f32,
    reach: f32,
    vector_only: bool,
    points: usize,
    gradients: Vec<String>,
}

fn combine(a: &Shapes, b: &Shapes, rule: OverlayRule) -> Shapes {
    if a.is_empty() {
        return match rule {
            OverlayRule::Union => b.clone(),
            _ => Vec::new(),
        };
    }
    if b.is_empty() {
        return match rule {
            OverlayRule::Intersect => Vec::new(),
            _ => a.clone(),
        };
    }
    a.overlay(b, rule, FillRule::NonZero)
}

fn composite(cells: &mut Vec<(Shapes, f32)>, shape: Shapes, alpha: f32, source: f32) {
    let mut rest = shape.clone();
    let mut next = Vec::new();
    for (cell, value) in cells.drain(..) {
        let inside = combine(&cell, &shape, OverlayRule::Intersect);
        let outside = combine(&cell, &shape, OverlayRule::Difference);
        rest = combine(&rest, &cell, OverlayRule::Difference);
        keep(&mut next, inside, source + value * (1.0 - alpha));
        keep(&mut next, outside, value);
    }
    keep(&mut next, rest, source);
    *cells = next;
}

fn keep(cells: &mut Vec<(Shapes, f32)>, shape: Shapes, value: f32) {
    if shape.is_empty() || value < 1.0 / 512.0 {
        return;
    }
    match cells
        .iter_mut()
        .find(|(_, v)| (*v - value).abs() < 1.0 / 512.0)
    {
        Some((cell, _)) => *cell = combine(cell, &shape, OverlayRule::Union),
        None => cells.push((shape, value)),
    }
}

fn masked(paints: Vec<Paint>, cells: &[(Shapes, f32)]) -> Vec<Paint> {
    let mut out = Vec::new();
    for paint in paints {
        for (cell, value) in cells {
            let shape = combine(&paint.shape, cell, OverlayRule::Intersect);
            if !shape.is_empty() {
                out.push(Paint {
                    shape,
                    ink: paint.ink,
                    alpha: paint.alpha * value.min(1.0),
                });
            }
        }
    }
    out
}

impl Baker {
    fn group(
        &mut self,
        group: &usvg::Group,
        ts: skia::Transform,
        alpha: f32,
        out: &mut Vec<Paint>,
    ) -> Option<()> {
        if group.blend_mode() != usvg::BlendMode::Normal
            || (!group.filters().is_empty() && !self.vector_only)
        {
            return None;
        }
        let ts = ts.pre_concat(group.transform());
        let alpha = alpha * group.opacity().get();
        if alpha <= 0.0 {
            return Some(());
        }
        let mut inside = Vec::new();
        for node in group.children() {
            match node {
                usvg::Node::Group(child) => self.group(child, ts, alpha, &mut inside)?,
                usvg::Node::Path(path) => self.path(path, ts, alpha, &mut inside)?,
                usvg::Node::Image(_) | usvg::Node::Text(_) => return None,
            }
        }
        if let Some(clip) = group.clip_path() {
            let region = self.clip(clip, ts)?;
            inside = masked(inside, &[(region, 1.0)]);
        }
        if let Some(mask) = group.mask() {
            let cells = self.mask(mask, ts)?;
            inside = masked(inside, &cells);
        }
        out.append(&mut inside);
        Some(())
    }

    fn mask(&mut self, mask: &usvg::Mask, ts: skia::Transform) -> Option<Vec<(Shapes, f32)>> {
        let mut paints = Vec::new();
        self.group(mask.root(), ts, 1.0, &mut paints)?;
        let mut cells = Vec::new();
        for paint in paints {
            let luminance = match (mask.kind(), paint.ink) {
                (_, Ink::Gradient(_)) => return None,
                (usvg::MaskType::Alpha, _) | (_, Ink::Current) => 1.0,
                (_, Ink::Rgb(r, g, b)) => {
                    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0
                }
            };
            composite(
                &mut cells,
                paint.shape,
                paint.alpha,
                paint.alpha * luminance,
            );
        }
        let rect = mask.rect().to_rect();
        let corners = [
            [rect.left(), rect.top()],
            [rect.right(), rect.top()],
            [rect.right(), rect.bottom()],
            [rect.left(), rect.bottom()],
        ];
        let area = self.polygon(&corners, ts);
        for (cell, _) in &mut cells {
            *cell = combine(cell, &area, OverlayRule::Intersect);
        }
        if let Some(inner) = mask.mask() {
            let inner = self.mask(inner, ts)?;
            let mut both = Vec::new();
            for (cell, value) in &cells {
                for (other, factor) in &inner {
                    keep(
                        &mut both,
                        combine(cell, other, OverlayRule::Intersect),
                        value * factor,
                    );
                }
            }
            cells = both;
        }
        Some(cells)
    }

    fn clip(&mut self, clip: &usvg::ClipPath, ts: skia::Transform) -> Option<Shapes> {
        let own = ts.pre_concat(clip.transform());
        let mut region = Vec::new();
        self.outline(clip.root(), own, &mut region)?;
        if let Some(inner) = clip.clip_path() {
            let inner = self.clip(inner, ts)?;
            region = combine(&region, &inner, OverlayRule::Intersect);
        }
        Some(region)
    }

    fn outline(
        &mut self,
        group: &usvg::Group,
        ts: skia::Transform,
        region: &mut Shapes,
    ) -> Option<()> {
        let ts = ts.pre_concat(group.transform());
        for node in group.children() {
            match node {
                usvg::Node::Group(child) => self.outline(child, ts, region)?,
                usvg::Node::Path(path) if path.is_visible() => {
                    let rule = path
                        .fill()
                        .map_or(FillRule::NonZero, |f| fill_rule(f.rule()));
                    let shape = self.flatten(path.data(), ts)?.simplify_shape(rule);
                    *region = combine(region, &shape, OverlayRule::Union);
                }
                _ => {}
            }
        }
        Some(())
    }

    fn path(
        &mut self,
        path: &usvg::Path,
        ts: skia::Transform,
        alpha: f32,
        out: &mut Vec<Paint>,
    ) -> Option<()> {
        if !path.is_visible() {
            return Some(());
        }
        let mut fill = Vec::new();
        if let Some(paint) = path.fill() {
            let shape = self
                .flatten(path.data(), ts)?
                .simplify_shape(fill_rule(paint.rule()));
            let alpha = alpha * paint.opacity().get();
            self.paint(shape, paint.paint(), ts, alpha, &mut fill)?;
        }
        let mut stroke = Vec::new();
        if let Some(paint) = path.stroke() {
            let shape = self.stroke(path.data(), paint, ts)?;
            let alpha = alpha * paint.opacity().get();
            self.paint(shape, paint.paint(), ts, alpha, &mut stroke)?;
        }
        if path.paint_order() == usvg::PaintOrder::StrokeAndFill {
            out.append(&mut stroke);
            out.append(&mut fill);
        } else {
            out.append(&mut fill);
            out.append(&mut stroke);
        }
        Some(())
    }

    fn stroke(
        &mut self,
        data: &skia::Path,
        paint: &usvg::Stroke,
        ts: skia::Transform,
    ) -> Option<Shapes> {
        let mut stroke = paint.to_tiny_skia();
        let scale = (ts.sx * ts.sy - ts.kx * ts.ky).abs().sqrt();
        let precision = (scale / (4.0 * self.tolerance)).max(1.0);
        let dashed;
        let data = match stroke.dash.take() {
            Some(dash) => match data.dash(&dash, precision) {
                Some(path) => {
                    dashed = path;
                    &dashed
                }
                None => return Some(Vec::new()),
            },
            None => data,
        };
        match data.stroke(&stroke, precision) {
            Some(outline) => Some(
                self.flatten(&outline, ts)?
                    .simplify_shape(FillRule::NonZero),
            ),
            None => Some(Vec::new()),
        }
    }

    fn paint(
        &mut self,
        shape: Shapes,
        paint: &usvg::Paint,
        ts: skia::Transform,
        alpha: f32,
        out: &mut Vec<Paint>,
    ) -> Option<()> {
        if shape.is_empty() || alpha <= 0.0 {
            return Some(());
        }
        match paint {
            usvg::Paint::Color(color) => {
                let ink = if *color == self.current {
                    Ink::Current
                } else {
                    Ink::Rgb(color.red, color.green, color.blue)
                };
                out.push(Paint { shape, ink, alpha });
                Some(())
            }
            usvg::Paint::LinearGradient(gradient) => {
                let tinted = gradient.stops().iter().all(|s| s.color() == self.current);
                if tinted || !self.vector_only {
                    return self.bands(shape, gradient, ts, alpha, out);
                }
                let geometry = format!(
                    r#"x1="{}" y1="{}" x2="{}" y2="{}""#,
                    gradient.x1(),
                    gradient.y1(),
                    gradient.x2(),
                    gradient.y2()
                );
                let ink = self.gradient("linearGradient", &geometry, gradient, ts);
                out.push(Paint { shape, ink, alpha });
                Some(())
            }
            usvg::Paint::RadialGradient(gradient) if self.vector_only => {
                let geometry = format!(
                    r#"cx="{}" cy="{}" r="{}" fx="{}" fy="{}" fr="{}""#,
                    gradient.cx(),
                    gradient.cy(),
                    gradient.r().get(),
                    gradient.fx(),
                    gradient.fy(),
                    gradient.fr().get()
                );
                let ink = self.gradient("radialGradient", &geometry, gradient, ts);
                out.push(Paint { shape, ink, alpha });
                Some(())
            }
            usvg::Paint::RadialGradient(_) | usvg::Paint::Pattern(_) => None,
        }
    }

    fn gradient(
        &mut self,
        tag: &str,
        geometry: &str,
        gradient: &usvg::BaseGradient,
        ts: skia::Transform,
    ) -> Ink {
        let at = self.gradients.len();
        let full = ts.pre_concat(gradient.transform());
        let spread = match gradient.spread_method() {
            usvg::SpreadMethod::Pad => "pad",
            usvg::SpreadMethod::Reflect => "reflect",
            usvg::SpreadMethod::Repeat => "repeat",
        };
        let mut element = format!(
            r#"<{tag} id="g{at}" gradientUnits="userSpaceOnUse" spreadMethod="{spread}" gradientTransform="matrix({} {} {} {} {} {})" {geometry}>"#,
            full.sx, full.ky, full.kx, full.sy, full.tx, full.ty
        );
        for stop in gradient.stops() {
            let color = stop.color();
            let paint = if color == self.current {
                "currentColor".to_owned()
            } else {
                format!("#{:02x}{:02x}{:02x}", color.red, color.green, color.blue)
            };
            let _ = write!(
                element,
                r#"<stop offset="{}" stop-color="{paint}" stop-opacity="{}"/>"#,
                stop.offset().get(),
                stop.opacity().get()
            );
        }
        let _ = write!(element, "</{tag}>");
        self.gradients.push(element);
        Ink::Gradient(at)
    }

    fn bands(
        &mut self,
        shape: Shapes,
        gradient: &usvg::LinearGradient,
        ts: skia::Transform,
        alpha: f32,
        out: &mut Vec<Paint>,
    ) -> Option<()> {
        let stops: Vec<(f32, f32)> = gradient
            .stops()
            .iter()
            .map(|s| (s.color() == self.current).then(|| (s.offset().get(), s.opacity().get())))
            .collect::<Option<_>>()?;
        if gradient.spread_method() != usvg::SpreadMethod::Pad {
            return None;
        }
        let rising = stops.windows(2).all(|w| w[0].1 <= w[1].1);
        let falling = stops.windows(2).all(|w| w[0].1 >= w[1].1);
        if !rising && !falling {
            return None;
        }
        let mut from = [gradient.x1(), gradient.y1()];
        let mut to = [gradient.x2(), gradient.y2()];
        if !rising {
            std::mem::swap(&mut from, &mut to);
        }
        let level = |at: f32| {
            let at = if rising { at } else { 1.0 - at };
            let mut last = stops[0];
            for &(offset, value) in &stops {
                if at <= offset {
                    if offset <= last.0 {
                        return value;
                    }
                    return last.1
                        + (value - last.1) * ((at - last.0) / (offset - last.0)).max(0.0);
                }
                last = (offset, value);
            }
            last.1
        };
        let full = ts.pre_concat(gradient.transform());
        let along = [to[0] - from[0], to[1] - from[1]];
        let across = [-along[1], along[0]];
        let length = {
            let x = full.sx * along[0] + full.kx * along[1];
            let y = full.ky * along[0] + full.sy * along[1];
            x.hypot(y)
        };
        if length <= f32::EPSILON {
            out.push(Paint {
                shape,
                ink: Ink::Current,
                alpha: alpha * stops[stops.len() - 1].1,
            });
            return Some(());
        }
        let far = (4.0 * self.reach / length).max(4.0);
        let mut drawn = level(0.0);
        if drawn > 0.0 {
            out.push(Paint {
                shape: shape.clone(),
                ink: Ink::Current,
                alpha: alpha * drawn,
            });
        }
        for band in 1..=BANDS {
            let target = level(band as f32 / BANDS as f32);
            if target - drawn < 1.0 / 512.0 || drawn >= 1.0 {
                continue;
            }
            let start = (band as f32 - 0.5) / BANDS as f32;
            let corner = |t: f32, side: f32| {
                [
                    from[0] + along[0] * t + across[0] * side,
                    from[1] + along[1] * t + across[1] * side,
                ]
            };
            let half = self.polygon(
                &[
                    corner(start, -far),
                    corner(far, -far),
                    corner(far, far),
                    corner(start, far),
                ],
                full,
            );
            let region = combine(&shape, &half, OverlayRule::Intersect);
            if !region.is_empty() {
                out.push(Paint {
                    shape: region,
                    ink: Ink::Current,
                    alpha: alpha * (target - drawn) / (1.0 - drawn),
                });
            }
            drawn = target;
        }
        Some(())
    }

    fn polygon(&self, corners: &[Point], ts: skia::Transform) -> Shapes {
        let contour: Vec<Point> = corners.iter().map(|&p| map(ts, p)).collect();
        vec![contour].simplify_shape(FillRule::NonZero)
    }

    fn flatten(&mut self, path: &skia::Path, ts: skia::Transform) -> Option<Contours> {
        let mut contours = Contours::new();
        let mut contour: Vec<Point> = Vec::new();
        let mut at = [0.0, 0.0];
        let mut start = at;
        let steps = |bend: f32| ((bend / self.tolerance).sqrt().ceil() as usize).clamp(1, 128);
        for segment in path.segments() {
            match segment {
                skia::PathSegment::MoveTo(p) => {
                    if contour.len() > 2 {
                        contours.push(std::mem::take(&mut contour));
                    }
                    at = map(ts, [p.x, p.y]);
                    start = at;
                    contour = vec![at];
                }
                skia::PathSegment::LineTo(p) => {
                    if contour.is_empty() {
                        contour.push(at);
                    }
                    at = map(ts, [p.x, p.y]);
                    contour.push(at);
                }
                skia::PathSegment::QuadTo(c, p) => {
                    if contour.is_empty() {
                        contour.push(at);
                    }
                    let (c, p) = (map(ts, [c.x, c.y]), map(ts, [p.x, p.y]));
                    let count = steps(0.25 * second(at, c, p));
                    for i in 1..=count {
                        let t = i as f32 / count as f32;
                        let u = 1.0 - t;
                        contour.push(
                            [0, 1].map(|k| u * u * at[k] + 2.0 * u * t * c[k] + t * t * p[k]),
                        );
                    }
                    at = p;
                }
                skia::PathSegment::CubicTo(c1, c2, p) => {
                    if contour.is_empty() {
                        contour.push(at);
                    }
                    let (c1, c2) = (map(ts, [c1.x, c1.y]), map(ts, [c2.x, c2.y]));
                    let p = map(ts, [p.x, p.y]);
                    let count = steps(0.75 * second(at, c1, c2).max(second(c1, c2, p)));
                    for i in 1..=count {
                        let t = i as f32 / count as f32;
                        let u = 1.0 - t;
                        contour.push([0, 1].map(|k| {
                            u * u * u * at[k]
                                + 3.0 * u * u * t * c1[k]
                                + 3.0 * u * t * t * c2[k]
                                + t * t * t * p[k]
                        }));
                    }
                    at = p;
                }
                skia::PathSegment::Close => {
                    if contour.len() > 2 {
                        contours.push(std::mem::take(&mut contour));
                    }
                    contour.clear();
                    at = start;
                }
            }
        }
        if contour.len() > 2 {
            contours.push(contour);
        }
        self.points += contours.iter().map(Vec::len).sum::<usize>();
        (self.points <= MAX_POINTS).then_some(contours)
    }
}

fn second(a: Point, b: Point, c: Point) -> f32 {
    (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1])
}

fn map(ts: skia::Transform, [x, y]: Point) -> Point {
    [ts.sx * x + ts.kx * y + ts.tx, ts.ky * x + ts.sy * y + ts.ty]
}

fn fill_rule(rule: usvg::FillRule) -> FillRule {
    match rule {
        usvg::FillRule::NonZero => FillRule::NonZero,
        usvg::FillRule::EvenOdd => FillRule::EvenOdd,
    }
}

fn document(width: f32, height: f32, paints: &[Paint], gradients: &[String]) -> String {
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}">"#
    );
    if !gradients.is_empty() {
        let _ = write!(out, "<defs>{}</defs>", gradients.concat());
    }
    for paint in paints {
        out.push_str(r#"<path d=""#);
        for contour in paint.shape.iter().flatten() {
            let mut command = 'M';
            for point in contour {
                out.push(command);
                number(&mut out, point[0]);
                out.push(' ');
                number(&mut out, point[1]);
                command = 'L';
            }
            out.push('Z');
        }
        match paint.ink {
            Ink::Current => out.push_str(r#"" fill="currentColor""#),
            Ink::Rgb(r, g, b) => {
                let _ = write!(out, r##"" fill="#{r:02x}{g:02x}{b:02x}""##);
            }
            Ink::Gradient(at) => {
                let _ = write!(out, r##"" fill="url(#g{at})""##);
            }
        }
        if paint.alpha < 0.999 {
            out.push_str(r#" fill-opacity=""#);
            number(&mut out, paint.alpha);
            out.push('"');
        }
        out.push_str("/>");
    }
    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(body: &str) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">{body}</svg>"#
        )
    }

    fn coordinates(markup: &str) -> Vec<f32> {
        markup
            .split(r#"<path d=""#)
            .skip(1)
            .filter_map(|path| path.split('"').next())
            .flat_map(|data| data.split(['M', 'L', 'Z', ' ']))
            .filter_map(|value| value.parse().ok())
            .collect()
    }

    fn baked(body: &str) -> String {
        bake(&svg(body), false).expect("a vector drawing")
    }

    #[test]
    fn a_mask_cuts_the_square_down_to_what_it_shows() {
        let out = baked(
            r##"<mask id="m"><circle cx="12" cy="12" r="8" fill="#fff"/></mask><path fill="currentColor" d="M0 0h24v24H0z" mask="url(#m)"/>"##,
        );
        assert!(!out.contains("<mask"));
        assert!(out.contains(r#"fill="currentColor""#));
        let values = coordinates(&out);
        assert!(!values.is_empty());
        assert!(values.iter().all(|v| (3.9..=20.1).contains(v)), "{out}");
    }

    #[test]
    fn black_in_a_mask_cuts_a_hole() {
        let out = baked(
            r##"<mask id="m"><path fill="#fff" d="M2 2h20v20H2z"/><path fill="#000" d="M8 8h8v8H8z"/></mask><path fill="currentColor" d="M0 0h24v24H0z" mask="url(#m)"/>"##,
        );
        assert_eq!(out.matches('M').count(), 2, "{out}");
        assert!(!out.contains("fill-opacity"), "{out}");
    }

    #[test]
    fn a_current_color_gradient_keeps_the_text_color() {
        let out = baked(
            r#"<defs><linearGradient id="g"><stop offset="0" stop-color="currentColor" stop-opacity="0"/><stop offset="1" stop-color="currentColor"/></linearGradient></defs><path fill="url(#g)" d="M0 0h24v24H0z"/>"#,
        );
        assert!(!out.contains("linearGradient"));
        assert!(out.matches(r#"fill="currentColor""#).count() > 4, "{out}");
        assert!(out.contains("fill-opacity"));
    }

    #[test]
    fn a_vector_only_drawing_keeps_the_mask_and_the_gradient() {
        let body = svg(
            r##"<defs><radialGradient id="g"><stop offset="0" stop-color="#f00"/><stop offset="1" stop-color="#00f"/></radialGradient></defs><mask id="m"><circle cx="12" cy="12" r="8" fill="#fff"/></mask><path fill="url(#g)" d="M0 0h24v24H0z" mask="url(#m)"/>"##,
        );
        assert_eq!(bake(&body, false), None);
        let out = bake(&body, true).expect("a vector drawing");
        assert!(out.contains(r#"<radialGradient id="g0""#), "{out}");
        assert!(out.contains(r##"fill="url(#g0)""##), "{out}");
        assert!(!out.contains("<mask"), "{out}");
        assert!(
            coordinates(&out).iter().all(|v| (3.9..=20.1).contains(v)),
            "{out}"
        );
    }

    #[test]
    fn what_has_no_vector_form_is_left_to_the_bitmap() {
        let filtered = svg(
            r#"<filter id="f"><feGaussianBlur stdDeviation="1"/></filter><path filter="url(#f)" d="M0 0h8v8z"/>"#,
        );
        assert_eq!(bake(&filtered, false), None);
    }
}
