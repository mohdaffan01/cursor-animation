use crate::settings::{hsl_to_rgb, Settings};

const SPARK_LIFETIME_MS: f32 = 550.0;
const MAX_SPARKS: usize = 180;

#[derive(Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
    time_ms: f32,
}

#[derive(Clone, Copy)]
struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    hue: f32,
    birth_ms: f32,
    life_ms: f32,
}

#[derive(Clone, Copy)]
struct RectI {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

pub struct TailRenderer {
    points: Vec<Point>,
    sparks: Vec<Spark>,
    target: Option<(f32, f32)>,
    smooth: Option<(f32, f32)>,
    rng_state: u64,
    prev_dirty: Option<RectI>,
    was_empty: bool,
}

impl TailRenderer {
    pub fn new(seed: u64) -> Self {
        Self {
            points: Vec::with_capacity(128),
            sparks: Vec::with_capacity(MAX_SPARKS),
            target: None,
            smooth: None,
            rng_state: seed.max(0x9E37_79B9_7F4A_7C15),
            prev_dirty: None,
            was_empty: true,
        }
    }

    fn rand_f32(&mut self) -> f32 {
        // Fast xorshift64 PRNG
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        ((x >> 40) as u32) as f32 / ((1u32 << 24) as f32)
    }

    fn spawn_spark(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        size: f32,
        life_ms: f32,
        base_hue: f32,
        now_ms: f32,
    ) {
        if self.sparks.len() >= MAX_SPARKS {
            self.sparks.remove(0);
        }
        let hue = (base_hue + (self.rand_f32() - 0.5) * 18.0 + 360.0) % 360.0;
        self.sparks.push(Spark {
            x,
            y,
            vx,
            vy,
            size,
            hue,
            birth_ms: now_ms,
            life_ms,
        });
    }

    pub fn trigger_click(&mut self, x: f32, y: f32, settings: &Settings, now_ms: f32) {
        let base_hue = settings.hue();
        let count = 8;
        for i in 0..count {
            let angle =
                (std::f32::consts::TAU * i as f32) / count as f32 + (self.rand_f32() - 0.5) * 0.4;
            let speed = 0.8 + self.rand_f32() * 1.4;
            let size = 0.8 + self.rand_f32() * 0.9;
            let life = 260.0 + self.rand_f32() * 160.0;
            self.spawn_spark(
                x,
                y,
                angle.cos() * speed,
                angle.sin() * speed,
                size,
                life,
                base_hue,
                now_ms,
            );
        }
    }

    pub fn clear_state(&mut self) {
        self.points.clear();
        self.sparks.clear();
        self.target = None;
        self.smooth = None;
    }

    /// Updates simulation and renders into premultiplied BGRA pixel buffer.
    /// Returns true if the layered window needs to be refreshed.
    pub fn update_and_draw(
        &mut self,
        buf: &mut [u32],
        width: i32,
        height: i32,
        cursor: (f32, f32),
        paused: bool,
        settings: &Settings,
        now_ms: f32,
    ) -> bool {
        // Clear previous dirty rectangle instead of the entire multi-monitor buffer
        if let Some(d) = self.prev_dirty.take() {
            clear_rect(buf, width, height, d);
        }

        if !paused {
            match (self.target, self.smooth) {
                (None, _) | (_, None) => {
                    self.target = Some(cursor);
                    self.smooth = Some(cursor);
                    self.points.push(Point {
                        x: cursor.0,
                        y: cursor.1,
                        time_ms: now_ms,
                    });
                }
                (Some(_), Some((sx, sy))) => {
                    self.target = Some(cursor);
                    let nx = sx + (cursor.0 - sx) * 0.45;
                    let ny = sy + (cursor.1 - sy) * 0.45;
                    self.smooth = Some((nx, ny));

                    let dist = self
                        .points
                        .last()
                        .map(|p| (nx - p.x).hypot(ny - p.y))
                        .unwrap_or(f32::INFINITY);

                    if dist > 0.5 {
                        self.points.push(Point {
                            x: nx,
                            y: ny,
                            time_ms: now_ms,
                        });

                        if settings.sparks {
                            let base_hue = settings.hue();
                            let spark_count = if dist > 10.0 {
                                2
                            } else if self.rand_f32() < 0.45 {
                                1
                            } else {
                                0
                            };
                            for _ in 0..spark_count {
                                let angle = self.rand_f32() * std::f32::consts::TAU;
                                let speed = 0.25 + self.rand_f32() * 1.1;
                                let size = 0.6 + self.rand_f32() * 0.9;
                                let life = SPARK_LIFETIME_MS * (0.65 + self.rand_f32() * 0.55);
                                let ox = (self.rand_f32() - 0.5) * 4.0;
                                let oy = (self.rand_f32() - 0.5) * 4.0;
                                self.spawn_spark(
                                    nx + ox,
                                    ny + oy,
                                    angle.cos() * speed,
                                    angle.sin() * speed,
                                    size,
                                    life,
                                    base_hue,
                                    now_ms,
                                );
                            }
                        }
                    }
                }
            }
        }

        // Drop expired tail points
        let cutoff = now_ms - settings.lifetime_ms;
        while let Some(first) = self.points.first() {
            if first.time_ms < cutoff {
                self.points.remove(0);
            } else {
                break;
            }
        }

        // Update spark physics & drop expired sparks
        let mut i = self.sparks.len();
        while i > 0 {
            i -= 1;
            let sp = &mut self.sparks[i];
            let progress = (now_ms - sp.birth_ms) / sp.life_ms;
            if progress >= 1.0 {
                self.sparks.remove(i);
                continue;
            }
            sp.x += sp.vx;
            sp.y += sp.vy;
            sp.vx *= 0.94;
            sp.vy *= 0.94;
            sp.vy += 0.03; // gentle gravity drift
        }

        let is_empty = self.points.len() < 2 && self.sparks.is_empty();
        if is_empty {
            let needs_final_clear = !self.was_empty;
            self.was_empty = true;
            return needs_final_clear;
        }
        self.was_empty = false;

        let mut dirty: Option<RectI> = None;
        let (r, g, b) = settings.rgb();

        // Draw smooth quadratic midpoint-interpolated trail
        if self.points.len() >= 2 {
            for idx in 1..self.points.len() {
                let prev = self.points[idx - 1];
                let curr = self.points[idx];
                let age = now_ms - curr.time_ms;
                let life = (1.0 - age / settings.lifetime_ms).clamp(0.0, 1.0);
                let eased = life * life;
                let line_width = (settings.width * life).max(0.2);

                let (start_x, start_y) = if idx > 1 {
                    let pp = self.points[idx - 2];
                    ((pp.x + prev.x) * 0.5, (pp.y + prev.y) * 0.5)
                } else {
                    (prev.x, prev.y)
                };

                let (end_x, end_y) = if idx < self.points.len() - 1 {
                    ((prev.x + curr.x) * 0.5, (prev.y + curr.y) * 0.5)
                } else {
                    (curr.x, curr.y)
                };

                // Soft outer glow
                if settings.glow > 0.0 {
                    draw_quad_curve(
                        buf,
                        width,
                        height,
                        start_x,
                        start_y,
                        prev.x,
                        prev.y,
                        end_x,
                        end_y,
                        (line_width + settings.glow) * 0.5,
                        r,
                        g,
                        b,
                        eased * 0.22,
                        &mut dirty,
                    );
                }

                // Crisp inner trail
                draw_quad_curve(
                    buf,
                    width,
                    height,
                    start_x,
                    start_y,
                    prev.x,
                    prev.y,
                    end_x,
                    end_y,
                    line_width * 0.5,
                    r,
                    g,
                    b,
                    life,
                    &mut dirty,
                );
            }
        }

        // Draw sparks
        for sp in &self.sparks {
            let progress = (now_ms - sp.birth_ms) / sp.life_ms;
            let life = (1.0 - progress).clamp(0.0, 1.0);
            let radius = (sp.size * life).max(0.3);
            let (sr, sg, sb) = hsl_to_rgb(sp.hue, 1.0, (0.55 + life * 0.20).min(0.95));
            draw_disc(buf, width, height, sp.x, sp.y, radius, sr, sg, sb, life, &mut dirty);
        }

        self.prev_dirty = dirty;
        true
    }
}

fn expand_dirty(dirty: &mut Option<RectI>, left: i32, top: i32, right: i32, bottom: i32) {
    match dirty {
        Some(d) => {
            d.left = d.left.min(left);
            d.top = d.top.min(top);
            d.right = d.right.max(right);
            d.bottom = d.bottom.max(bottom);
        }
        None => {
            *dirty = Some(RectI {
                left,
                top,
                right,
                bottom,
            });
        }
    }
}

fn clear_rect(buf: &mut [u32], width: i32, height: i32, rect: RectI) {
    let x0 = rect.left.clamp(0, width);
    let x1 = rect.right.clamp(0, width);
    let y0 = rect.top.clamp(0, height);
    let y1 = rect.bottom.clamp(0, height);
    for y in y0..y1 {
        let row_start = (y * width + x0) as usize;
        let row_end = (y * width + x1) as usize;
        buf[row_start..row_end].fill(0);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_quad_curve(
    buf: &mut [u32],
    width: i32,
    height: i32,
    x0: f32,
    y0: f32,
    cx: f32,
    cy: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    r: u8,
    g: u8,
    b: u8,
    alpha: f32,
    dirty: &mut Option<RectI>,
) {
    if alpha <= 0.002 || radius <= 0.05 {
        return;
    }

    let approx_len = (cx - x0).hypot(cy - y0) + (x1 - cx).hypot(y1 - cy);
    let steps = (approx_len * 0.75).ceil().clamp(2.0, 24.0) as usize;

    let mut px = x0;
    let mut py = y0;
    for s in 1..=steps {
        let t = s as f32 / steps as f32;
        let it = 1.0 - t;
        let qx = it * it * x0 + 2.0 * it * t * cx + t * t * x1;
        let qy = it * it * y0 + 2.0 * it * t * cy + t * t * y1;
        draw_capsule(buf, width, height, px, py, qx, qy, radius, r, g, b, alpha, dirty);
        px = qx;
        py = qy;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_capsule(
    buf: &mut [u32],
    width: i32,
    height: i32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    r: u8,
    g: u8,
    b: u8,
    alpha: f32,
    dirty: &mut Option<RectI>,
) {
    let pad = radius.ceil() as i32 + 2;
    let min_x = (x0.min(x1).floor() as i32 - pad).clamp(0, width - 1);
    let max_x = (x0.max(x1).ceil() as i32 + pad).clamp(0, width - 1);
    let min_y = (y0.min(y1).floor() as i32 - pad).clamp(0, height - 1);
    let max_y = (y0.max(y1).ceil() as i32 + pad).clamp(0, height - 1);

    if min_x > max_x || min_y > max_y {
        return;
    }
    expand_dirty(dirty, min_x, min_y, max_x + 1, max_y + 1);

    let dx = x1 - x0;
    let dy = y1 - y0;
    let len_sq = dx * dx + dy * dy;

    for y in min_y..=max_y {
        let fy = y as f32 + 0.5;
        let row_offset = y * width;
        for x in min_x..=max_x {
            let fx = x as f32 + 0.5;
            let dist = if len_sq <= 1e-4 {
                (fx - x0).hypot(fy - y0)
            } else {
                let t = (((fx - x0) * dx + (fy - y0) * dy) / len_sq).clamp(0.0, 1.0);
                let proj_x = x0 + t * dx;
                let proj_y = y0 + t * dy;
                (fx - proj_x).hypot(fy - proj_y)
            };

            // 1px anti-aliased edge
            let cov = (radius + 0.5 - dist).clamp(0.0, 1.0);
            if cov > 0.0 {
                let a = (alpha * cov).clamp(0.0, 1.0);
                blend_premul(&mut buf[(row_offset + x) as usize], r, g, b, a);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_disc(
    buf: &mut [u32],
    width: i32,
    height: i32,
    cx: f32,
    cy: f32,
    radius: f32,
    r: u8,
    g: u8,
    b: u8,
    alpha: f32,
    dirty: &mut Option<RectI>,
) {
    let pad = radius.ceil() as i32 + 2;
    let min_x = (cx.floor() as i32 - pad).clamp(0, width - 1);
    let max_x = (cx.ceil() as i32 + pad).clamp(0, width - 1);
    let min_y = (cy.floor() as i32 - pad).clamp(0, height - 1);
    let max_y = (cy.ceil() as i32 + pad).clamp(0, height - 1);

    if min_x > max_x || min_y > max_y {
        return;
    }
    expand_dirty(dirty, min_x, min_y, max_x + 1, max_y + 1);

    for y in min_y..=max_y {
        let fy = y as f32 + 0.5;
        let row_offset = y * width;
        for x in min_x..=max_x {
            let fx = x as f32 + 0.5;
            let dist = (fx - cx).hypot(fy - cy);
            let cov = (radius + 0.5 - dist).clamp(0.0, 1.0);
            if cov > 0.0 {
                let a = (alpha * cov).clamp(0.0, 1.0);
                blend_premul(&mut buf[(row_offset + x) as usize], r, g, b, a);
            }
        }
    }
}

#[inline(always)]
fn blend_premul(dst: &mut u32, sr: u8, sg: u8, sb: u8, sa: f32) {
    // Source-over premultiplied BGRA blending
    let inv = 1.0 - sa;
    let dp = *dst;
    let da = ((dp >> 24) & 0xFF) as f32 / 255.0;
    let dr = ((dp >> 16) & 0xFF) as f32 / 255.0;
    let dg = ((dp >> 8) & 0xFF) as f32 / 255.0;
    let db = (dp & 0xFF) as f32 / 255.0;

    let sr_f = sr as f32 / 255.0;
    let sg_f = sg as f32 / 255.0;
    let sb_f = sb as f32 / 255.0;

    let out_a = (sa + da * inv).clamp(0.0, 1.0);
    let out_r = (sr_f * sa + dr * inv).clamp(0.0, 1.0);
    let out_g = (sg_f * sa + dg * inv).clamp(0.0, 1.0);
    let out_b = (sb_f * sa + db * inv).clamp(0.0, 1.0);

    let oa = (out_a * 255.0).round() as u32;
    let or = (out_r * 255.0).round() as u32;
    let og = (out_g * 255.0).round() as u32;
    let ob = (out_b * 255.0).round() as u32;

    *dst = (oa << 24) | (or << 16) | (og << 8) | ob;
}
