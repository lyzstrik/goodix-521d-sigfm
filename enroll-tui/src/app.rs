use std::time::{Duration, Instant};

use crate::cli::{CliArgs, FINGERS};
use crate::dbus::{DeviceClaimGuard, FprintClient, FprintError, FprintEvent};
use crate::fingerprint::RenderMood;
use crate::tui::{
    install_signal_handlers, is_interrupted, poll_events, read_key, stdout_is_tty, take_resized,
    terminal_size, write_frame, ColorSupport, Key, TerminalGuard,
};
use crate::ui::{
    compute_canvas_for_term, enrollment_status_message, render_enrollment, render_finger_selector,
    render_verification, verify_status_message, EnrollViewState, SelectorViewState, SensorBanner,
    VerifyViewState,
};

const DEFAULT_STAGES: usize = 32;
const FRAME_MS: i32 = 50; // ~20 FPS

pub fn run(args: &CliArgs) -> Result<(), String> {
    install_signal_handlers();
    let colors = ColorSupport::detect();

    if !stdout_is_tty() {
        return Err("Interactive terminal (TTY) required.".to_string());
    }

    let client = FprintClient::connect().map_err(format_fprint_error)?;
    let dev_path = client.get_default_device().map_err(format_fprint_error)?;
    let device_name = client
        .get_device_name(&dev_path)
        .unwrap_or_else(|| "Goodix 27c6:521d".to_string());
    let user_label = display_user_label(&args.user);

    if args.verify {
        let finger = args.finger.as_deref().unwrap_or("any").to_string();
        let mut guard = client
            .claim_device(&dev_path, &args.user)
            .map_err(format_fprint_error)?;
        let _tty = TerminalGuard::enter_raw().map_err(|e| format!("Terminal error: {e}"))?;
        return run_verify_live(&mut guard, &device_name, &finger, &user_label, colors);
    }

    let enrolled = client
        .list_enrolled_fingers(&dev_path, &args.user)
        .map_err(format_fprint_error)?;

    let _tty = TerminalGuard::enter_raw().map_err(|e| format!("Terminal error: {e}"))?;

    let (finger_id, replace_selected) = if let Some(ref f) = args.finger {
        (f.clone(), args.replace)
    } else {
        match run_finger_selector(&device_name, &user_label, &enrolled, args.replace, colors)? {
            Some(sel) => sel,
            None => return Ok(()),
        }
    };

    let mut guard = client
        .claim_device(&dev_path, &args.user)
        .map_err(format_fprint_error)?;

    if args.delete_all {
        guard
            .delete_enrolled_fingers_all()
            .map_err(format_fprint_error)?;
    } else if replace_selected {
        guard
            .delete_enrolled_finger(&finger_id)
            .map_err(format_fprint_error)?;
    }

    let total_stages = client
        .get_num_enroll_stages(&dev_path)
        .map(|n| n as usize)
        .unwrap_or(DEFAULT_STAGES);

    let initial_present = client
        .get_prop_bool(&dev_path, "finger-present")
        .unwrap_or(false);
    let initial_needed = client
        .get_prop_bool(&dev_path, "finger-needed")
        .unwrap_or(true);

    run_enroll_live(
        &mut guard,
        &device_name,
        &finger_id,
        &user_label,
        total_stages,
        initial_present,
        initial_needed,
        colors,
    )
}

fn display_user_label(user: &str) -> String {
    if !user.is_empty() {
        return user.to_string();
    }
    std::env::var("USER")
        .ok()
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| "current user".to_string())
}

pub fn format_fprint_error(err: FprintError) -> String {
    match err {
        FprintError::PermissionDenied(detail) => format!(
            "Permission denied by PolicyKit ({detail}).\n\
             Run with: sudo goodix521d-enroll\n\
             ($SUDO_USER is detected automatically so your user account is enrolled.)"
        ),
        FprintError::NoSuchDevice(_) => {
            "No fingerprint reader detected by fprintd.\n\
             Check that the Goodix 27c6:521d USB sensor is connected and fprintd is using libfprint-goodix521d."
                .to_string()
        }
        FprintError::AlreadyInUse(_) => {
            "Fingerprint reader is already in use by another process.".to_string()
        }
        FprintError::FingerAlreadyEnrolled(_) => {
            "This finger is already enrolled.\n\
             Run again with --replace or --delete-all to re-enroll it."
                .to_string()
        }
        FprintError::NoEnrolledPrints(_) => {
            "No enrolled fingerprints found for this user.".to_string()
        }
        FprintError::ServiceUnavailable(detail) => format!(
            "fprintd D-Bus service unavailable ({detail}).\n\
             Check service status with: systemctl status fprintd"
        ),
        other => other.to_string(),
    }
}

fn run_finger_selector(
    device_name: &str,
    user_label: &str,
    enrolled: &[String],
    pre_replace: bool,
    colors: ColorSupport,
) -> Result<Option<(String, bool)>, String> {
    let mut selected_idx = FINGERS
        .iter()
        .position(|f| f.id == "right-index-finger")
        .unwrap_or(6);
    let mut confirm_replace = false;
    let mut status_msg: Option<&str> = None;

    loop {
        if is_interrupted() {
            return Ok(None);
        }
        let _ = take_resized();
        let (cols, rows) = terminal_size();
        let frame = render_finger_selector(
            &SelectorViewState {
                device_name,
                user_label,
                selected_idx,
                enrolled,
                confirm_replace,
                status_msg,
            },
            cols,
            rows,
            colors,
        );
        write_frame(&frame).map_err(|e| format!("Display error: {e}"))?;

        let (stdin_ready, _) = poll_events(None, 100);
        if !stdin_ready {
            continue;
        }
        while let Some(key) = read_key() {
            match key {
                Key::CtrlC | Key::Quit | Key::Esc => {
                    if confirm_replace {
                        confirm_replace = false;
                        status_msg = None;
                    } else {
                        return Ok(None);
                    }
                }
                Key::Up | Key::Down => {
                    const VISUAL_ORDER: [usize; 10] = [4, 3, 2, 1, 0, 5, 6, 7, 8, 9];
                    confirm_replace = false;
                    status_msg = None;
                    let pos = VISUAL_ORDER
                        .iter()
                        .position(|&idx| idx == selected_idx)
                        .unwrap_or(0);
                    let next_pos = if key == Key::Up {
                        (pos + VISUAL_ORDER.len() - 1) % VISUAL_ORDER.len()
                    } else {
                        (pos + 1) % VISUAL_ORDER.len()
                    };
                    selected_idx = VISUAL_ORDER[next_pos];
                }
                Key::Left | Key::Right => {
                    confirm_replace = false;
                    status_msg = None;
                    selected_idx = FINGERS.len() - 1 - selected_idx;
                }
                Key::Digit(n) => {
                    confirm_replace = false;
                    status_msg = None;
                    if let Some(pos) = FINGERS.iter().position(|f| f.key_num == n) {
                        selected_idx = pos;
                    }
                }
                Key::Yes if confirm_replace => {
                    let f = FINGERS[selected_idx];
                    return Ok(Some((f.id.to_string(), true)));
                }
                Key::No if confirm_replace => {
                    confirm_replace = false;
                    status_msg = Some("Replace cancelled.");
                }
                Key::Replace => {
                    let f = FINGERS[selected_idx];
                    return Ok(Some((f.id.to_string(), true)));
                }
                Key::Enter => {
                    let f = FINGERS[selected_idx];
                    let already = enrolled.iter().any(|e| e == f.id);
                    if already && !pre_replace && !confirm_replace {
                        confirm_replace = true;
                        status_msg = None;
                    } else {
                        return Ok(Some((f.id.to_string(), already || pre_replace)));
                    }
                }
                _ => {}
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_enroll_live(
    guard: &mut DeviceClaimGuard<'_>,
    device_name: &str,
    finger_id: &str,
    user_label: &str,
    total_stages: usize,
    initial_present: bool,
    initial_needed: bool,
    colors: ColorSupport,
) -> Result<(), String> {
    guard.enroll_start(finger_id).map_err(format_fprint_error)?;

    let (mut term_cols, mut term_rows) = terminal_size();
    let mut canvas = compute_canvas_for_term(term_cols, term_rows, total_stages);

    let mut completed_stages = 0usize;
    let mut flash_stage: Option<usize> = None;
    let mut flash_until: Option<Instant> = None;
    let mut warn_until: Option<Instant> = None;
    let mut banner = SensorBanner::Ready;
    let mut finger_present = initial_present;
    let mut finger_needed = initial_needed;
    let mut retries = 0usize;
    let mut done = false;
    let mut fatal_err: Option<String> = None;

    let start = Instant::now();
    let dbus_fd = guard.unix_fd();

    loop {
        if is_interrupted() {
            return Ok(());
        }

        if take_resized() {
            let (nc, nr) = terminal_size();
            if nc != term_cols || nr != term_rows {
                term_cols = nc;
                term_rows = nr;
                canvas = compute_canvas_for_term(term_cols, term_rows, total_stages);
            }
        }

        let now = Instant::now();
        if flash_until.is_some_and(|t| now >= t) {
            flash_until = None;
            flash_stage = None;
        }
        if warn_until.is_some_and(|t| now >= t) {
            warn_until = None;
            if !done {
                banner = if finger_present {
                    SensorBanner::FingerDown
                } else {
                    SensorBanner::Ready
                };
            }
        }

        let mood = if fatal_err.is_some() {
            RenderMood::Error
        } else if done {
            RenderMood::Completed
        } else if warn_until.is_some() {
            RenderMood::Warning
        } else if flash_until.is_some() {
            RenderMood::FlashSuccess
        } else {
            RenderMood::Normal
        };

        let phase = start.elapsed().as_secs_f32() * 4.5;
        let frame = render_enrollment(
            &canvas,
            &EnrollViewState {
                device_name,
                finger_id,
                user_label,
                total_stages,
                completed_stages,
                flash_stage,
                mood,
                banner,
                finger_present,
                finger_needed,
                retries,
                phase,
            },
            term_cols,
            term_rows,
            colors,
        );
        write_frame(&frame).map_err(|e| format!("Display error: {e}"))?;

        let (stdin_ready, dbus_ready) = poll_events(dbus_fd, FRAME_MS);

        if stdin_ready {
            while let Some(key) = read_key() {
                match key {
                    Key::CtrlC | Key::Quit | Key::Esc => {
                        if let Some(err) = fatal_err {
                            return Err(err);
                        }
                        return Ok(());
                    }
                    Key::Enter if done || fatal_err.is_some() => {
                        if let Some(err) = fatal_err {
                            return Err(err);
                        }
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }

        if dbus_ready || !done {
            for ev in guard.pop_events() {
                match ev {
                    FprintEvent::PropertiesChanged {
                        finger_present: fp,
                        finger_needed: fned,
                        num_enroll_stages,
                    } => {
                        if let Some(p) = fp {
                            finger_present = p;
                            if !done && fatal_err.is_none() && warn_until.is_none() {
                                banner = if p {
                                    SensorBanner::FingerDown
                                } else if flash_until.is_some() {
                                    SensorBanner::StagePassed
                                } else {
                                    SensorBanner::Ready
                                };
                            }
                        }
                        if let Some(n) = fned {
                            finger_needed = n;
                        }
                        if let Some(nst) = num_enroll_stages {
                            if nst > 0 && nst as usize != canvas.plan.total_stages {
                                canvas =
                                    compute_canvas_for_term(term_cols, term_rows, nst as usize);
                            }
                        }
                    }
                    FprintEvent::EnrollStatus {
                        result,
                        done: is_done,
                    } => {
                        if result == "enroll-stage-passed" {
                            completed_stages = (completed_stages + 1).min(canvas.plan.total_stages);
                            flash_stage = Some(completed_stages);
                            flash_until = Some(Instant::now() + Duration::from_millis(420));
                            warn_until = None;
                            banner = SensorBanner::StagePassed;
                        } else if result == "enroll-completed" {
                            completed_stages = canvas.plan.total_stages;
                            flash_stage = None;
                            flash_until = None;
                            warn_until = None;
                            banner = SensorBanner::Completed;
                            finger_needed = false;
                            done = true;
                            let _ = guard.enroll_stop();
                        } else {
                            let (msg, is_err, is_retry) = enrollment_status_message(&result);
                            if is_retry {
                                retries += 1;
                                warn_until = Some(Instant::now() + Duration::from_millis(1200));
                                banner = SensorBanner::Retry(msg);
                            } else if is_err || is_done {
                                banner = SensorBanner::Failed(msg);
                                fatal_err = Some(msg.to_string());
                                done = true;
                                let _ = guard.enroll_stop();
                            }
                        }
                        if is_done && !done {
                            done = true;
                            let _ = guard.enroll_stop();
                        }
                    }
                    FprintEvent::Disconnected => {
                        banner = SensorBanner::Failed("D-Bus connection lost");
                        fatal_err = Some("Lost D-Bus connection to fprintd.".to_string());
                        done = true;
                    }
                    _ => {}
                }
            }
        }
    }
}

fn run_verify_live(
    guard: &mut DeviceClaimGuard<'_>,
    device_name: &str,
    finger: &str,
    user_label: &str,
    colors: ColorSupport,
) -> Result<(), String> {
    guard.verify_start(finger).map_err(format_fprint_error)?;

    let (mut term_cols, mut term_rows) = terminal_size();
    let mut canvas = compute_canvas_for_term(term_cols, term_rows, DEFAULT_STAGES);

    let mut selected_finger: Option<String> = None;
    let mut finger_present = false;
    let mut finger_needed = true;
    let mut attempts = 0usize;
    let mut matches = 0usize;
    let mut finished = false;
    let mut mood = RenderMood::VerifyIdle;
    let mut banner = SensorBanner::VerifyReady;
    let mut reset_mood_at: Option<Instant> = None;

    let start = Instant::now();
    let dbus_fd = guard.unix_fd();

    loop {
        if is_interrupted() {
            return Ok(());
        }

        if take_resized() {
            let (nc, nr) = terminal_size();
            if nc != term_cols || nr != term_rows {
                term_cols = nc;
                term_rows = nr;
                canvas = compute_canvas_for_term(term_cols, term_rows, DEFAULT_STAGES);
            }
        }

        if let Some(t) = reset_mood_at {
            if Instant::now() >= t && !finished {
                reset_mood_at = None;
                mood = RenderMood::VerifyIdle;
                banner = if finger_present {
                    SensorBanner::FingerDown
                } else {
                    SensorBanner::VerifyReady
                };
            }
        }

        let phase = start.elapsed().as_secs_f32() * 4.5;
        let frame = render_verification(
            &canvas,
            &VerifyViewState {
                device_name,
                requested_finger: finger,
                selected_finger: selected_finger.as_deref(),
                user_label,
                mood,
                banner,
                finger_present,
                finger_needed,
                attempts,
                matches,
                finished,
                phase,
            },
            term_cols,
            term_rows,
            colors,
        );
        write_frame(&frame).map_err(|e| format!("Display error: {e}"))?;

        let (stdin_ready, _) = poll_events(dbus_fd, FRAME_MS);
        if stdin_ready {
            while let Some(key) = read_key() {
                match key {
                    Key::CtrlC | Key::Quit | Key::Esc => return Ok(()),
                    Key::Replace | Key::Enter if finished => {
                        selected_finger = None;
                        finished = false;
                        finger_present = false;
                        finger_needed = true;
                        mood = RenderMood::VerifyIdle;
                        banner = SensorBanner::VerifyReady;
                        guard.verify_start(finger).map_err(format_fprint_error)?;
                    }
                    _ => {}
                }
            }
        }

        for ev in guard.pop_events() {
            match ev {
                FprintEvent::VerifyFingerSelected(f) => {
                    selected_finger = Some(f);
                }
                FprintEvent::PropertiesChanged {
                    finger_present: fp,
                    finger_needed: fned,
                    ..
                } => {
                    if let Some(p) = fp {
                        finger_present = p;
                        if !finished && reset_mood_at.is_none() {
                            banner = if p {
                                SensorBanner::FingerDown
                            } else {
                                SensorBanner::VerifyReady
                            };
                        }
                    }
                    if let Some(n) = fned {
                        finger_needed = n;
                    }
                }
                FprintEvent::VerifyStatus { result, done } => match result.as_str() {
                    "verify-match" => {
                        attempts += 1;
                        matches += 1;
                        mood = RenderMood::VerifyMatch;
                        banner = SensorBanner::VerifyMatch;
                        finger_needed = false;
                        finished = true;
                        let _ = guard.verify_stop();
                    }
                    "verify-no-match" => {
                        attempts += 1;
                        mood = RenderMood::VerifyNoMatch;
                        banner = SensorBanner::VerifyNoMatch;
                        finger_needed = false;
                        finished = true;
                        let _ = guard.verify_stop();
                    }
                    "verify-disconnected" | "verify-unknown-error" => {
                        mood = RenderMood::Error;
                        banner = SensorBanner::Failed(verify_status_message(&result));
                        finished = true;
                        let _ = guard.verify_stop();
                    }
                    _ => {
                        mood = RenderMood::Warning;
                        banner = SensorBanner::Retry(verify_status_message(&result));
                        reset_mood_at = Some(Instant::now() + Duration::from_millis(1100));
                        if done {
                            finished = true;
                            let _ = guard.verify_stop();
                        }
                    }
                },
                FprintEvent::Disconnected => {
                    mood = RenderMood::Error;
                    banner = SensorBanner::Failed("D-Bus connection lost");
                    finished = true;
                }
                _ => {}
            }
        }
    }
}
