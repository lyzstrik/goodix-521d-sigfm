use crate::cli::{finger_label, FINGERS};
use crate::fingerprint::{adaptive_canvas_size, FingerprintCanvas, RenderMood};
use crate::tui::ColorSupport;

const RGB_WHITE: (u8, u8, u8) = (240, 240, 245);
const RGB_LIGHT: (u8, u8, u8) = (190, 190, 200);
const RGB_MUTED: (u8, u8, u8) = (140, 140, 150);
const RGB_QUIET: (u8, u8, u8) = (96, 96, 100);
const RGB_DARK_GRAY: (u8, u8, u8) = (62, 62, 68);
const RGB_GREEN: (u8, u8, u8) = (120, 210, 160);
const RGB_AMBER: (u8, u8, u8) = (215, 165, 95);
const RGB_RED: (u8, u8, u8) = (220, 110, 110);

const LEFT_FINGERS: [usize; 5] = [4, 3, 2, 1, 0];
const RIGHT_FINGERS: [usize; 5] = [5, 6, 7, 8, 9];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorBanner {
    Ready,
    FingerDown,
    StagePassed,
    Retry(&'static str),
    Completed,
    VerifyReady,
    VerifyMatch,
    VerifyNoMatch,
    Failed(&'static str),
}

pub struct EnrollViewState<'a> {
    #[allow(dead_code)]
    pub device_name: &'a str,
    pub finger_id: &'a str,
    pub user_label: &'a str,
    pub total_stages: usize,
    pub completed_stages: usize,
    pub flash_stage: Option<usize>,
    pub mood: RenderMood,
    pub banner: SensorBanner,
    pub finger_present: bool,
    #[allow(dead_code)]
    pub finger_needed: bool,
    #[allow(dead_code)]
    pub retries: usize,
    pub phase: f32,
}

pub struct VerifyViewState<'a> {
    #[allow(dead_code)]
    pub device_name: &'a str,
    pub requested_finger: &'a str,
    pub selected_finger: Option<&'a str>,
    #[allow(dead_code)]
    pub user_label: &'a str,
    pub mood: RenderMood,
    pub banner: SensorBanner,
    pub finger_present: bool,
    #[allow(dead_code)]
    pub finger_needed: bool,
    #[allow(dead_code)]
    pub attempts: usize,
    #[allow(dead_code)]
    pub matches: usize,
    pub finished: bool,
    pub phase: f32,
}

pub struct SelectorViewState<'a> {
    #[allow(dead_code)]
    pub device_name: &'a str,
    pub user_label: &'a str,
    pub selected_idx: usize,
    pub enrolled: &'a [String],
    pub confirm_replace: bool,
    pub status_msg: Option<&'a str>,
}

pub fn visible_width(s: &str) -> usize {
    let mut count = 0usize;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for nc in chars.by_ref() {
                    if ('@'..='~').contains(&nc) {
                        break;
                    }
                }
            }
            continue;
        }
        count += 1;
    }
    count
}

fn pad_to_width(s: &str, width: usize) -> String {
    let vis = visible_width(s);
    if vis < width {
        let mut out = String::with_capacity(s.len() + (width - vis));
        out.push_str(s);
        for _ in 0..(width - vis) {
            out.push(' ');
        }
        out
    } else if vis == width {
        s.to_string()
    } else {
        truncate_ansi(s, width)
    }
}

fn truncate_ansi(s: &str, max_vis: usize) -> String {
    let mut out = String::new();
    let mut count = 0usize;
    let mut chars = s.chars().peekable();
    let mut had_ansi = false;
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            had_ansi = true;
            out.push(c);
            if chars.peek() == Some(&'[') {
                out.push(chars.next().unwrap());
                for nc in chars.by_ref() {
                    out.push(nc);
                    if ('@'..='~').contains(&nc) {
                        break;
                    }
                }
            }
            continue;
        }
        if count >= max_vis {
            break;
        }
        out.push(c);
        count += 1;
    }
    if had_ansi {
        out.push_str("\x1b[0m");
    }
    out
}

fn center_horizontally(line: &str, term_cols: u16) -> String {
    let cols = term_cols as usize;
    if cols == 0 {
        return line.to_string();
    }
    let vis = visible_width(line);
    if vis > cols {
        return truncate_ansi(line, cols);
    }
    let pad = (cols - vis) / 2;
    if pad == 0 {
        return line.to_string();
    }
    let mut out = String::with_capacity(pad + line.len());
    for _ in 0..pad {
        out.push(' ');
    }
    out.push_str(line);
    out
}

fn layout_centered_column(content: Vec<String>, term_cols: u16, term_rows: u16) -> String {
    let rows = term_rows as usize;
    let top_pad = rows.saturating_sub(content.len()) / 2;
    let mut screen = Vec::with_capacity(top_pad + content.len());
    for _ in 0..top_pad {
        screen.push(String::new());
    }
    for line in content {
        if line.is_empty() {
            screen.push(String::new());
        } else {
            screen.push(center_horizontally(&line, term_cols));
        }
    }
    finalize_screen(&screen)
}

fn finalize_screen(lines: &[String]) -> String {
    let mut out = String::with_capacity(lines.len() * 80);
    out.push_str("\x1b[H");
    for (idx, line) in lines.iter().enumerate() {
        out.push_str(line);
        out.push_str("\x1b[K");
        if idx + 1 < lines.len() {
            out.push_str("\r\n");
        }
    }
    out.push_str("\x1b[J");
    out
}

fn fg(colors: ColorSupport, rgb: (u8, u8, u8)) -> String {
    colors.fg_rgb(rgb.0, rgb.1, rgb.2)
}

pub fn render_progress_bar(
    completed: usize,
    total: usize,
    width: usize,
    colors: ColorSupport,
) -> String {
    let total = total.max(1);
    let completed = completed.min(total);
    let filled = if completed >= total {
        width
    } else if completed == 0 {
        0
    } else {
        ((completed * width) / total)
            .max(1)
            .min(width.saturating_sub(1))
    };

    let white = fg(colors, RGB_WHITE);
    let dark_gray = fg(colors, RGB_DARK_GRAY);
    let reset = colors.reset();

    let mut bar = String::new();
    if filled > 0 {
        bar.push_str(&white);
        for _ in 0..filled {
            bar.push('━');
        }
    }
    if filled < width {
        bar.push_str(&dark_gray);
        for _ in filled..width {
            bar.push('─');
        }
    }
    bar.push_str(reset);
    bar
}

pub fn render_enrollment(
    canvas: &FingerprintCanvas,
    state: &EnrollViewState<'_>,
    term_cols: u16,
    term_rows: u16,
    colors: ColorSupport,
) -> String {
    let reset = colors.reset();
    let bold = colors.bold();
    let white = fg(colors, RGB_WHITE);
    let light = fg(colors, RGB_LIGHT);
    let muted = fg(colors, RGB_MUTED);
    let quiet = fg(colors, RGB_QUIET);
    let green = fg(colors, RGB_GREEN);
    let amber = fg(colors, RGB_AMBER);
    let red = fg(colors, RGB_RED);

    let finger_name = finger_label(state.finger_id);
    let mut header_text = finger_name.to_string();
    if !state.user_label.is_empty() {
        header_text.push_str(&format!(" ({})", state.user_label));
    }
    let header = format!("{muted}{header_text}{reset}");

    let fp_lines = canvas.render_lines(
        state.completed_stages,
        state.flash_stage,
        state.phase,
        state.mood,
        colors,
    );

    let active_zone = canvas
        .plan
        .active_zone_for_completed(state.completed_stages);
    let completed = state.completed_stages >= state.total_stages;
    let failed = matches!(state.banner, SensorBanner::Failed(_)) || state.mood == RenderMood::Error;

    let guidance = if failed {
        format!("{bold}{red}Failed{reset}  {muted}Enrollment interrupted{reset}")
    } else if completed {
        format!("{bold}{green}✓ Done{reset}  {muted}Fingerprint enrolled{reset}")
    } else if let Some(z) = active_zone {
        format!(
            "{bold}{white}{}{reset}  {muted}{}{reset}",
            z.pad_hint(),
            z.instruction()
        )
    } else {
        String::new()
    };

    let bar_w = canvas.cols.saturating_sub(10).clamp(18, 24);
    let bar = render_progress_bar(state.completed_stages, state.total_stages, bar_w, colors);
    let progress = format!(
        "{bar}  {muted}{}/{}{reset}",
        state.completed_stages.min(state.total_stages),
        state.total_stages
    );

    let footer = match state.banner {
        SensorBanner::Failed(msg) => format!("{red}{msg}{reset}"),
        SensorBanner::Retry(msg) => format!("{amber}{msg}{reset}"),
        _ if completed => format!("{quiet}q quit{reset}"),
        _ if state.finger_present => format!("{light}Finger detected...{reset}"),
        _ => format!("{quiet}q quit{reset}"),
    };

    let mut content = Vec::with_capacity(6 + fp_lines.len());
    content.push(header);
    content.push(String::new());
    content.extend(fp_lines);
    content.push(String::new());
    content.push(guidance);
    content.push(progress);
    content.push(footer);

    layout_centered_column(content, term_cols, term_rows)
}

pub fn render_verification(
    canvas: &FingerprintCanvas,
    state: &VerifyViewState<'_>,
    term_cols: u16,
    term_rows: u16,
    colors: ColorSupport,
) -> String {
    let reset = colors.reset();
    let bold = colors.bold();
    let white = fg(colors, RGB_WHITE);
    let light = fg(colors, RGB_LIGHT);
    let muted = fg(colors, RGB_MUTED);
    let quiet = fg(colors, RGB_QUIET);
    let green = fg(colors, RGB_GREEN);
    let amber = fg(colors, RGB_AMBER);
    let red = fg(colors, RGB_RED);

    let shown_finger = state.selected_finger.unwrap_or(state.requested_finger);
    let finger_title = if shown_finger == "any" {
        "Any finger"
    } else {
        finger_label(shown_finger)
    };
    let title = format!("{muted}Verify · {finger_title}{reset}");

    let fp_mood = if state.mood == RenderMood::VerifyIdle && state.finger_present {
        RenderMood::Normal
    } else {
        state.mood
    };
    let fp_lines =
        canvas.render_lines(canvas.plan.total_stages, None, state.phase, fp_mood, colors);

    let status = match state.banner {
        SensorBanner::VerifyMatch => format!("{bold}{green}Matched{reset}"),
        SensorBanner::VerifyNoMatch => format!("{bold}{red}No match{reset}"),
        SensorBanner::Failed(msg) => format!("{bold}{red}{msg}{reset}"),
        SensorBanner::Retry(msg) => format!("{amber}{msg}{reset}"),
        _ if state.finger_present => format!("{white}Finger detected...{reset}"),
        _ => format!("{light}Place finger{reset}"),
    };

    let footer = if state.finished {
        format!("{quiet}Enter retry · q quit{reset}")
    } else {
        format!("{quiet}q quit{reset}")
    };

    let mut content = Vec::with_capacity(5 + fp_lines.len());
    content.push(title);
    content.push(String::new());
    content.extend(fp_lines);
    content.push(String::new());
    content.push(status);
    content.push(footer);

    layout_centered_column(content, term_cols, term_rows)
}

pub fn render_finger_selector(
    state: &SelectorViewState<'_>,
    term_cols: u16,
    term_rows: u16,
    colors: ColorSupport,
) -> String {
    let reset = colors.reset();
    let muted = fg(colors, RGB_MUTED);
    let quiet = fg(colors, RGB_QUIET);
    let dark_gray = fg(colors, RGB_DARK_GRAY);
    let amber = fg(colors, RGB_AMBER);

    let is_enrolled = |id: &str| state.enrolled.iter().any(|x| x == id);
    let sel_finger = FINGERS[state.selected_idx];

    let mut header_text = "Select finger".to_string();
    if !state.user_label.is_empty() {
        header_text.push_str(&format!(" ({})", state.user_label));
    }

    let mut content = Vec::with_capacity(11);
    content.push(format!("{muted}{header_text}{reset}"));
    content.push(String::new());

    let col_hdr = format!(
        "    {muted}{}{reset}        {muted}{}{reset}",
        pad_to_width("Left", 11),
        pad_to_width("Right", 11)
    );
    content.push(col_hdr);
    content.push(format!("    {dark_gray}{}{reset}", "─".repeat(30)));

    for row_i in 0..5 {
        let l_idx = LEFT_FINGERS[row_i];
        let r_idx = RIGHT_FINGERS[row_i];
        let left_cell = format_selector_cell(
            l_idx,
            state.selected_idx == l_idx,
            is_enrolled(FINGERS[l_idx].id),
            colors,
        );
        let right_cell = format_selector_cell(
            r_idx,
            state.selected_idx == r_idx,
            is_enrolled(FINGERS[r_idx].id),
            colors,
        );
        content.push(format!("{left_cell}    {right_cell}"));
    }

    content.push(String::new());
    let footer = if state.confirm_replace {
        format!("{amber}Replace {}? [y/N]{reset}", sel_finger.label)
    } else if let Some(msg) = state.status_msg {
        format!("{amber}{msg}{reset}  {quiet}↑↓ select · Enter confirm · q quit{reset}")
    } else {
        format!("{quiet}↑↓ select · Enter confirm · q quit{reset}")
    };
    content.push(footer);

    layout_centered_column(content, term_cols, term_rows)
}

fn format_selector_cell(idx: usize, focused: bool, enrolled: bool, colors: ColorSupport) -> String {
    let f = FINGERS[idx];
    let reset = colors.reset();
    let bold = colors.bold();
    let white = fg(colors, RGB_WHITE);
    let muted = fg(colors, RGB_MUTED);
    let dark_gray = fg(colors, RGB_DARK_GRAY);
    let green = fg(colors, RGB_GREEN);

    let pointer = if focused {
        format!("{bold}{white}▸{reset}")
    } else {
        " ".to_string()
    };
    let dot = if enrolled {
        format!("{green}●{reset}")
    } else {
        format!("{dark_gray}○{reset}")
    };
    let name = pad_to_width(f.short, 11);
    let styled_name = if focused {
        format!("{bold}{white}{name}{reset}")
    } else {
        format!("{muted}{name}{reset}")
    };

    format!("{pointer} {dot} {styled_name}")
}

pub fn enrollment_status_message(status: &str) -> (&'static str, bool, bool) {
    // Returns (message, is_error, is_retry)
    match status {
        "enroll-retry-scan" => ("Press more firmly (~0.5 s)", false, true),
        "enroll-swipe-too-short" => ("Hold finger slightly longer (~0.5 s)", false, true),
        "enroll-too-fast" => ("Too fast — hold finger steady (~0.5 s)", false, true),
        "enroll-finger-not-centered" => ("Center finger on sensor", false, true),
        "enroll-remove-and-retry" => ("Lift and place finger again", false, true),
        "enroll-duplicate" => (
            "Fingerprint already enrolled on another finger",
            true,
            false,
        ),
        "enroll-data-full" => ("Storage full — delete a print first", true, false),
        "enroll-disconnected" => ("Sensor disconnected during enrollment", true, false),
        "enroll-failed" => ("Enrollment failed", true, false),
        _ => ("Unknown sensor error", true, false),
    }
}

pub fn verify_status_message(status: &str) -> &'static str {
    match status {
        "verify-retry-scan" => "Press more firmly (~0.5 s)",
        "verify-swipe-too-short" => "Hold finger slightly longer (~0.5 s)",
        "verify-too-fast" => "Too fast — hold finger steady (~0.5 s)",
        "verify-finger-not-centered" => "Center finger on sensor",
        "verify-remove-and-retry" => "Lift and place finger again",
        "verify-disconnected" => "Sensor disconnected",
        _ => "Verification error",
    }
}

pub fn compute_canvas_for_term(
    term_cols: u16,
    term_rows: u16,
    total_stages: usize,
) -> FingerprintCanvas {
    let (cw, ch) = adaptive_canvas_size(term_cols, term_rows);
    FingerprintCanvas::generate(cw, ch, total_stages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_width_ignores_ansi_sequences() {
        let s = "\x1b[38;2;120;210;160m\x1b[1m✓ Centre\x1b[0m";
        assert_eq!(visible_width(s), 8);
    }

    #[test]
    fn render_enrollment_is_minimalist_and_unboxed() {
        let canvas = FingerprintCanvas::generate(42, 22, 32);
        let enroll = render_enrollment(
            &canvas,
            &EnrollViewState {
                device_name: "Goodix 27c6:521d",
                finger_id: "right-index-finger",
                user_label: "lyzi",
                total_stages: 32,
                completed_stages: 14,
                flash_stage: Some(14),
                mood: RenderMood::FlashSuccess,
                banner: SensorBanner::StagePassed,
                finger_present: false,
                finger_needed: true,
                retries: 2,
                phase: 1.2,
            },
            104,
            32,
            ColorSupport::TrueColor,
        );
        assert!(enroll.contains("Right index (lyzi)"));
        assert!(enroll.contains("14/32"));
        assert!(enroll.contains('━'));
        assert!(enroll.contains('─'));
        assert!(enroll.contains("← Left edge"));
        assert!(enroll.contains("q quit"));
        assert!(!enroll.contains('╭'));
        assert!(!enroll.contains("Zone cible"));
        assert!(!enroll.contains("Reprises"));

        let retry = render_enrollment(
            &canvas,
            &EnrollViewState {
                device_name: "Goodix 27c6:521d",
                finger_id: "right-index-finger",
                user_label: "",
                total_stages: 32,
                completed_stages: 8,
                flash_stage: None,
                mood: RenderMood::Warning,
                banner: SensorBanner::Retry("Center finger on sensor"),
                finger_present: false,
                finger_needed: true,
                retries: 1,
                phase: 0.5,
            },
            80,
            28,
            ColorSupport::TrueColor,
        );
        assert!(retry.contains("Center finger on sensor"));
        assert!(retry.contains("↑ Fingertip"));
        assert!(!retry.contains("q quit"));

        let down = render_enrollment(
            &canvas,
            &EnrollViewState {
                device_name: "Goodix 27c6:521d",
                finger_id: "right-index-finger",
                user_label: "",
                total_stages: 32,
                completed_stages: 32,
                flash_stage: None,
                mood: RenderMood::Completed,
                banner: SensorBanner::Completed,
                finger_present: false,
                finger_needed: false,
                retries: 0,
                phase: 0.0,
            },
            80,
            28,
            ColorSupport::TrueColor,
        );
        assert!(down.contains("✓ Done"));
        assert!(down.contains("32/32"));
    }

    #[test]
    fn render_verification_states_are_clean() {
        let canvas = FingerprintCanvas::generate(36, 18, 32);

        let idle = render_verification(
            &canvas,
            &VerifyViewState {
                device_name: "Goodix 27c6:521d",
                requested_finger: "any",
                selected_finger: None,
                user_label: "lyzi",
                mood: RenderMood::VerifyIdle,
                banner: SensorBanner::VerifyReady,
                finger_present: false,
                finger_needed: true,
                attempts: 0,
                matches: 0,
                finished: false,
                phase: 0.0,
            },
            90,
            28,
            ColorSupport::TrueColor,
        );
        assert!(idle.contains("Verify · Any finger"));
        assert!(idle.contains("Place finger"));
        assert!(idle.contains("q quit"));
        assert!(idle.contains("\x1b[38;2;108;108;116m"));
        assert!(!idle.contains('╭'));

        let finger_down = render_verification(
            &canvas,
            &VerifyViewState {
                device_name: "Goodix 27c6:521d",
                requested_finger: "right-index-finger",
                selected_finger: None,
                user_label: "lyzi",
                mood: RenderMood::VerifyIdle,
                banner: SensorBanner::FingerDown,
                finger_present: true,
                finger_needed: true,
                attempts: 0,
                matches: 0,
                finished: false,
                phase: 0.2,
            },
            90,
            28,
            ColorSupport::TrueColor,
        );
        assert!(finger_down.contains("Verify · Right index"));
        assert!(finger_down.contains("Finger detected..."));
        assert!(finger_down.contains("\x1b[38;2;240;240;245m"));

        let matched = render_verification(
            &canvas,
            &VerifyViewState {
                device_name: "Goodix 27c6:521d",
                requested_finger: "any",
                selected_finger: Some("right-index-finger"),
                user_label: "lyzi",
                mood: RenderMood::VerifyMatch,
                banner: SensorBanner::VerifyMatch,
                finger_present: false,
                finger_needed: false,
                attempts: 1,
                matches: 1,
                finished: true,
                phase: 0.5,
            },
            90,
            28,
            ColorSupport::TrueColor,
        );
        assert!(matched.contains("Matched"));
        assert!(matched.contains("Enter retry · q quit"));
        assert!(matched.contains("\x1b[38;2;120;210;160m"));
    }

    #[test]
    fn render_finger_selector_is_minimalist_two_column_table() {
        let selector = render_finger_selector(
            &SelectorViewState {
                device_name: "Goodix 27c6:521d",
                user_label: "lyzi",
                selected_idx: 6,
                enrolled: &["right-index-finger".to_string()],
                confirm_replace: false,
                status_msg: None,
            },
            90,
            28,
            ColorSupport::None,
        );
        assert!(selector.contains("Left"));
        assert!(selector.contains("Right"));
        assert!(selector.contains("Thumb"));
        assert!(selector.contains("Index"));
        assert!(selector.contains("Middle"));
        assert!(selector.contains("Ring"));
        assert!(selector.contains("Little"));
        assert!(selector.contains("▸ ● Index"));
        assert!(selector.contains("○ Thumb"));
        assert!(selector.contains("↑↓ select · Enter confirm · q quit"));
        assert!(!selector.contains('╭'));
        assert!(!selector.contains("\x1b[38;2"));

        let confirm = render_finger_selector(
            &SelectorViewState {
                device_name: "Goodix 27c6:521d",
                user_label: "lyzi",
                selected_idx: 6,
                enrolled: &["right-index-finger".to_string()],
                confirm_replace: true,
                status_msg: None,
            },
            90,
            28,
            ColorSupport::None,
        );
        assert!(confirm.contains("Replace Right index? [y/N]"));
    }
}
