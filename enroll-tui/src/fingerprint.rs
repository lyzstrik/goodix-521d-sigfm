use std::f32::consts::PI;

use crate::tui::ColorSupport;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Centre = 0,
    Tip = 1,
    Left = 2,
    Right = 3,
    Base = 4,
    Edges = 5,
}

impl Zone {
    pub const ALL: [Zone; 6] = [
        Zone::Centre,
        Zone::Tip,
        Zone::Left,
        Zone::Right,
        Zone::Base,
        Zone::Edges,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn pad_hint(self) -> &'static str {
        match self {
            Self::Centre => "● Center",
            Self::Tip => "↑ Fingertip",
            Self::Left => "← Left edge",
            Self::Right => "→ Right edge",
            Self::Base => "↓ Lower pad",
            Self::Edges => "↻ Slight angle",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            Self::Centre => "Place finger flat",
            Self::Tip => "Shift slightly up",
            Self::Left => "Roll slightly left",
            Self::Right => "Roll slightly right",
            Self::Base => "Shift slightly down",
            Self::Edges => "Vary angle slightly",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZonePlan {
    pub total_stages: usize,
    pub counts: [usize; 6],
    pub starts: [usize; 6],
}

impl ZonePlan {
    pub fn for_stages(total_stages: usize) -> Self {
        let total = total_stages.max(1);
        const WEIGHTS: [usize; 6] = [6, 6, 6, 6, 4, 4];
        const WEIGHT_SUM: usize = 32;

        let mut counts = [0usize; 6];

        if total < 6 {
            for count in counts.iter_mut().take(total) {
                *count = 1;
            }
        } else {
            let mut remainders = [(0usize, 0usize); 6];
            let mut used = 0usize;
            for z in 0..6 {
                let num = total * WEIGHTS[z];
                let q = (num / WEIGHT_SUM).max(1);
                counts[z] = q;
                used += q;
                remainders[z] = (num % WEIGHT_SUM, z);
            }
            if used < total {
                remainders.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
                let mut idx = 0;
                while used < total {
                    let z = remainders[idx % 6].1;
                    counts[z] += 1;
                    used += 1;
                    idx += 1;
                }
            } else if used > total {
                let mut z = 5usize;
                while used > total {
                    if counts[z] > 1 {
                        counts[z] -= 1;
                        used -= 1;
                    }
                    z = if z == 0 { 5 } else { z - 1 };
                }
            }
        }

        let mut starts = [0usize; 6];
        let mut acc = 0usize;
        for z in 0..6 {
            starts[z] = acc;
            acc += counts[z];
        }

        Self {
            total_stages: total,
            counts,
            starts,
        }
    }

    pub fn active_zone_for_completed(&self, completed_stages: usize) -> Option<Zone> {
        if completed_stages >= self.total_stages {
            return None;
        }
        for z in Zone::ALL {
            let idx = z.index();
            let start = self.starts[idx];
            let end = start + self.counts[idx];
            if completed_stages >= start && completed_stages < end {
                return Some(z);
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderMood {
    Normal,
    FlashSuccess,
    Warning,
    Error,
    Completed,
    VerifyIdle,
    VerifyMatch,
    VerifyNoMatch,
}

#[derive(Debug, Clone)]
pub struct FingerprintCanvas {
    pub cols: usize,
    pub rows: usize,
    pub plan: ZonePlan,
    /// For each dot (y * dot_w + x): None if not a ridge, else Some(1-based stage index).
    dot_stage: Vec<Option<usize>>,
    dot_zone: Vec<Option<Zone>>,
}

pub fn adaptive_canvas_size(term_cols: u16, term_rows: u16) -> (usize, usize) {
    if term_cols >= 94 && term_rows >= 32 {
        (42, 22)
    } else if term_cols >= 76 && term_rows >= 26 {
        (36, 18)
    } else if term_cols >= 58 && term_rows >= 22 {
        (30, 15)
    } else if term_cols >= 46 && term_rows >= 18 {
        (24, 12)
    } else {
        (20, 10)
    }
}

impl FingerprintCanvas {
    pub fn generate(cols: usize, rows: usize, total_stages: usize) -> Self {
        let cols = cols.max(12);
        let rows = rows.max(8);
        let plan = ZonePlan::for_stages(total_stages);
        let dot_w = cols * 2;
        let dot_h = rows * 4;
        let total_dots = dot_w * dot_h;

        let mut is_ridge = vec![false; total_dots];
        let mut dot_zone = vec![None; total_dots];
        let mut raw_score = vec![0.0f32; total_dots];
        let mut zone_dots: [Vec<(f32, usize)>; 6] = Default::default();

        for py in 0..dot_h {
            let y = (py as f32 + 0.5) / (dot_h as f32) * 2.0 - 1.0;
            for px in 0..dot_w {
                let x = (px as f32 + 0.5) / (dot_w as f32) * 2.0 - 1.0;
                let idx = py * dot_w + px;

                let (inside, norm_r, ridge) = sample_ridge(x, y);
                if !inside || !ridge {
                    continue;
                }
                is_ridge[idx] = true;

                let (mut zone, score) = classify_zone(x, y, norm_r);
                if plan.counts[zone.index()] == 0 {
                    zone = fallback_active_zone(&plan, zone);
                }
                dot_zone[idx] = Some(zone);
                raw_score[idx] = score;
                zone_dots[zone.index()].push((score, idx));
            }
        }

        let mut dot_stage = vec![None; total_dots];
        for (z, zdots) in zone_dots.iter_mut().enumerate() {
            let count = plan.counts[z];
            if count == 0 || zdots.is_empty() {
                continue;
            }
            zdots.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            let len = zdots.len();
            for (rank, &(_, dot_idx)) in zdots.iter().enumerate() {
                let local_stage = ((rank * count) / len).min(count - 1);
                dot_stage[dot_idx] = Some(plan.starts[z] + local_stage + 1);
            }
        }

        Self {
            cols,
            rows,
            plan,
            dot_stage,
            dot_zone,
        }
    }

    #[cfg(test)]
    pub fn total_ridge_dots(&self) -> usize {
        self.dot_stage.iter().filter(|s| s.is_some()).count()
    }

    #[cfg(test)]
    pub fn captured_dots_at(&self, completed_stages: usize) -> usize {
        self.dot_stage
            .iter()
            .filter(|s| matches!(s, Some(st) if *st <= completed_stages))
            .count()
    }

    pub fn render_lines(
        &self,
        completed_stages: usize,
        flash_stage: Option<usize>,
        phase: f32,
        mood: RenderMood,
        colors: ColorSupport,
    ) -> Vec<String> {
        let dot_w = self.cols * 2;
        let active_zone = self.plan.active_zone_for_completed(completed_stages);
        let pulse = 0.5 + 0.5 * phase.sin();

        let ghost = (62u8, 62u8, 68u8);
        let active_low = (150u8, 150u8, 160u8);
        let active_high = (215u8, 215u8, 225u8);
        let active_rgb = lerp_rgb(active_low, active_high, pulse);
        let captured = (240u8, 240u8, 245u8);
        let flash_white = (255u8, 255u8, 255u8);
        let soft_green = (120u8, 210u8, 160u8);
        let soft_amber = (215u8, 165u8, 95u8);
        let soft_red = (220u8, 110u8, 110u8);
        let verify_idle = (108u8, 108u8, 116u8);

        let mut lines = Vec::with_capacity(self.rows);
        for crow in 0..self.rows {
            let mut line = String::with_capacity(self.cols * 16);
            let mut prev_rgb: Option<(u8, u8, u8)> = None;

            for ccol in 0..self.cols {
                let mut mask: u8 = 0;
                let mut has_flash = false;
                let mut captured_count = 0u8;
                let mut active_count = 0u8;
                let mut total_on = 0u8;

                for dy in 0..4 {
                    for dx in 0..2 {
                        let px = ccol * 2 + dx;
                        let py = crow * 4 + dy;
                        let idx = py * dot_w + px;
                        if let Some(st) = self.dot_stage[idx] {
                            mask |= braille_bit(dx, dy);
                            total_on += 1;
                            if flash_stage == Some(st) {
                                has_flash = true;
                            }
                            if st <= completed_stages {
                                captured_count += 1;
                            } else if self.dot_zone[idx] == active_zone {
                                active_count += 1;
                            }
                        }
                    }
                }

                if mask == 0 {
                    if prev_rgb.is_some() {
                        line.push_str(colors.reset());
                        prev_rgb = None;
                    }
                    line.push(' ');
                    continue;
                }

                let rgb = match mood {
                    RenderMood::Completed | RenderMood::VerifyMatch => soft_green,
                    RenderMood::VerifyNoMatch => soft_red,
                    RenderMood::VerifyIdle => verify_idle,
                    RenderMood::Warning | RenderMood::Error => {
                        let accent = if mood == RenderMood::Error {
                            soft_red
                        } else {
                            soft_amber
                        };
                        if active_zone.is_none() || active_count > 0 || has_flash {
                            accent
                        } else if captured_count > 0 {
                            captured
                        } else {
                            ghost
                        }
                    }
                    RenderMood::Normal | RenderMood::FlashSuccess => {
                        if has_flash && mood == RenderMood::FlashSuccess {
                            flash_white
                        } else if captured_count * 2 >= total_on {
                            captured
                        } else if active_count > 0 {
                            active_rgb
                        } else if captured_count > 0 {
                            captured
                        } else {
                            ghost
                        }
                    }
                };

                if prev_rgb != Some(rgb) {
                    line.push_str(&colors.fg_rgb(rgb.0, rgb.1, rgb.2));
                    prev_rgb = Some(rgb);
                }
                let ch = char::from_u32(0x2800 + mask as u32).unwrap_or(' ');
                line.push(ch);
            }

            if prev_rgb.is_some() {
                line.push_str(colors.reset());
            }
            lines.push(line);
        }

        lines
    }
}

fn fallback_active_zone(plan: &ZonePlan, orig: Zone) -> Zone {
    for z in Zone::ALL {
        if plan.counts[z.index()] > 0 && z == orig {
            return z;
        }
    }
    let mut best = Zone::Centre;
    for z in Zone::ALL.iter().rev() {
        if plan.counts[z.index()] > 0 {
            best = *z;
            if z.index() <= orig.index() {
                return *z;
            }
        }
    }
    best
}

fn braille_bit(dx: usize, dy: usize) -> u8 {
    match (dx, dy) {
        (0, 0) => 0x01,
        (0, 1) => 0x02,
        (0, 2) => 0x04,
        (0, 3) => 0x40,
        (1, 0) => 0x08,
        (1, 1) => 0x10,
        (1, 2) => 0x20,
        (1, 3) => 0x80,
        _ => 0,
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        ((x as f32) + ((y as f32) - (x as f32)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

/// Evaluate anatomical fingertip silhouette and natural loop/whorl ridge field.
fn sample_ridge(x: f32, y: f32) -> (bool, f32, bool) {
    let taper = if y < 0.0 {
        0.14 * y * y
    } else {
        -0.05 * y * (1.0 - y)
    };
    let rx = (0.78 - taper).clamp(0.54, 0.85);
    let ry = 0.90;
    let norm_r = ((x / rx).powi(2) + (y / ry).powi(2)).sqrt();
    let bottom_limit = 0.87 - 0.06 * x * x;

    if norm_r > 1.0 || y > bottom_limit {
        return (false, norm_r, false);
    }

    // Core offset slightly above geometric center and tilted like a natural fingertip whorl/loop.
    let dx = x - 0.025;
    let dy = y + 0.085;
    let cos_t = 0.990; // ~8 deg
    let sin_t = 0.140;
    let u = dx * cos_t + dy * sin_t;
    let v = -dx * sin_t + dy * cos_t;

    let v_curved = v - 0.11 * u * u;
    let r_loop = ((u * 1.16).powi(2) + (v_curved * 0.83).powi(2)).sqrt();

    // Lower basal ridges open smoothly into sweeping horizontal arches.
    let arch_d = 0.62 + (y - 0.18) * 0.78 - 0.13 * x * x;
    let w = smoothstep(0.14, 0.74, y);
    let d = r_loop * (1.0 - w) + arch_d * w;

    // Gentle organic waviness so ridges look like skin rather than synthetic rings.
    let warp = 0.025 * (3.7 * x + 2.1 * y).sin()
        + 0.016 * (5.3 * x - 4.1 * y).cos()
        + 0.009 * (8.1 * x + 6.4 * y).sin();

    // Subtle ridge bifurcation modulation near the outer loop flanks.
    let freq = 10.6 + 0.45 * (1.0 - norm_r);
    let phase = 2.0 * PI * freq * (d + warp);
    let ridge_wave = phase.cos();

    let threshold = if norm_r > 0.96 { 0.24 } else { 0.08 };
    (true, norm_r, ridge_wave > threshold)
}

fn classify_zone(x: f32, y: f32, norm_r: f32) -> (Zone, f32) {
    let centre_r = ((x / 0.37).powi(2) + ((y + 0.04) / 0.39).powi(2)).sqrt();
    if centre_r <= 1.0 {
        return (Zone::Centre, centre_r);
    }
    if norm_r > 0.83 {
        let angle = (y.atan2(x) + PI) / (2.0 * PI);
        return (Zone::Edges, angle * 0.7 + norm_r * 0.3);
    }
    if y < -0.14 && x.abs() <= (-y + 0.16) * 1.15 {
        let s = ((-y - 0.14) / 0.76).clamp(0.0, 1.0);
        return (Zone::Tip, s);
    }
    if y > 0.20 && x.abs() <= (y + 0.12) * 1.15 {
        let s = ((y - 0.20) / 0.68).clamp(0.0, 1.0);
        return (Zone::Base, s);
    }
    if x < 0.0 {
        let s = ((-x) / 0.80).clamp(0.0, 1.0);
        (Zone::Left, s)
    } else {
        let s = (x / 0.80).clamp(0.0, 1.0);
        (Zone::Right, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_plan_mappings_for_various_totals() {
        let p32 = ZonePlan::for_stages(32);
        assert_eq!(p32.counts, [6, 6, 6, 6, 4, 4]);
        assert_eq!(p32.counts.iter().sum::<usize>(), 32);
        assert_eq!(p32.active_zone_for_completed(0), Some(Zone::Centre));
        assert_eq!(p32.active_zone_for_completed(6), Some(Zone::Tip));
        assert_eq!(p32.active_zone_for_completed(12), Some(Zone::Left));
        assert_eq!(p32.active_zone_for_completed(18), Some(Zone::Right));
        assert_eq!(p32.active_zone_for_completed(24), Some(Zone::Base));
        assert_eq!(p32.active_zone_for_completed(28), Some(Zone::Edges));
        assert_eq!(p32.active_zone_for_completed(32), None);

        let p16 = ZonePlan::for_stages(16);
        assert_eq!(p16.counts.iter().sum::<usize>(), 16);
        assert!(p16.counts.iter().all(|&c| c >= 1));

        let p5 = ZonePlan::for_stages(5);
        assert_eq!(p5.counts.iter().sum::<usize>(), 5);
        assert_eq!(p5.counts, [1, 1, 1, 1, 1, 0]);
    }

    #[test]
    fn canvas_has_realistic_ridges_and_monotonic_progress() {
        let canvas = FingerprintCanvas::generate(42, 22, 32);
        let total = canvas.total_ridge_dots();
        let max_dots = 42 * 2 * 22 * 4;
        assert!(total > 1000 && total < max_dots / 2);

        let mut prev = 0;
        for stage in 1..=32 {
            let captured = canvas.captured_dots_at(stage);
            assert!(
                captured > prev,
                "stage {stage} did not increase captured dots ({captured} <= {prev})"
            );
            prev = captured;
        }
        assert_eq!(prev, total);

        let lines = canvas.render_lines(
            14,
            Some(14),
            0.7,
            RenderMood::FlashSuccess,
            ColorSupport::TrueColor,
        );
        assert_eq!(lines.len(), 22);
        assert!(lines
            .iter()
            .any(|l| l.chars().any(|c| ('\u{2801}'..='\u{28ff}').contains(&c))));
    }

    #[test]
    fn palette_uses_refined_monochrome_and_restrained_accents() {
        let canvas = FingerprintCanvas::generate(30, 15, 32);
        let enroll_joined = canvas
            .render_lines(
                14,
                Some(14),
                0.0,
                RenderMood::FlashSuccess,
                ColorSupport::TrueColor,
            )
            .join("\n");
        assert!(enroll_joined.contains("\x1b[38;2;240;240;245m"));
        assert!(enroll_joined.contains("\x1b[38;2;255;255;255m"));
        assert!(enroll_joined.contains("\x1b[38;2;62;62;68m"));
        assert!(!enroll_joined.contains("56;189;248"));
        assert!(!enroll_joined.contains("250;204;21"));

        let done_joined = canvas
            .render_lines(
                32,
                None,
                0.0,
                RenderMood::Completed,
                ColorSupport::TrueColor,
            )
            .join("\n");
        assert!(done_joined.contains("\x1b[38;2;120;210;160m"));

        let no_match_joined = canvas
            .render_lines(
                32,
                None,
                0.0,
                RenderMood::VerifyNoMatch,
                ColorSupport::TrueColor,
            )
            .join("\n");
        assert!(no_match_joined.contains("\x1b[38;2;220;110;110m"));

        let idle_joined = canvas
            .render_lines(
                32,
                None,
                0.0,
                RenderMood::VerifyIdle,
                ColorSupport::TrueColor,
            )
            .join("\n");
        assert!(idle_joined.contains("\x1b[38;2;108;108;116m"));
    }

    #[test]
    fn canvas_handles_small_stage_counts_cleanly() {
        for total in [5usize, 16usize] {
            let canvas = FingerprintCanvas::generate(32, 16, total);
            let mut prev = 0;
            for stage in 1..=total {
                let cap = canvas.captured_dots_at(stage);
                assert!(cap > prev);
                prev = cap;
            }
            assert_eq!(prev, canvas.total_ridge_dots());
        }
    }
}
