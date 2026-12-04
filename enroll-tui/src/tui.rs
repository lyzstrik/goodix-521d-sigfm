use std::env;
use std::io::{self, Write};
use std::os::raw::{c_int, c_uchar, c_uint, c_ulong, c_ushort, c_void};
use std::sync::atomic::{AtomicBool, Ordering};

const STDIN_FILENO: c_int = 0;
const STDOUT_FILENO: c_int = 1;

const TCSANOW: c_int = 0;
const TCSAFLUSH: c_int = 2;

const ICANON: c_uint = 0x0002;
const ECHO: c_uint = 0x0008;
const ISIG: c_uint = 0x0001;
const IEXTEN: c_uint = 0x8000;
const IXON: c_uint = 0x0400;
const ICRNL: c_uint = 0x0100;
const BRKINT: c_uint = 0x0002;
const INPCK: c_uint = 0x0010;
const ISTRIP: c_uint = 0x0020;

const VTIME: usize = 5;
const VMIN: usize = 6;

const TIOCGWINSZ: c_ulong = 0x5413;
const POLLIN: i16 = 0x0001;

const SIGINT: c_int = 2;
const SIGTERM: c_int = 15;
const SIGWINCH: c_int = 28;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Termios {
    pub c_iflag: c_uint,
    pub c_oflag: c_uint,
    pub c_cflag: c_uint,
    pub c_lflag: c_uint,
    pub c_line: c_uchar,
    pub c_cc: [c_uchar; 32],
    pub c_ispeed: c_uint,
    pub c_ospeed: c_uint,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Winsize {
    ws_row: c_ushort,
    ws_col: c_ushort,
    ws_xpixel: c_ushort,
    ws_ypixel: c_ushort,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SigAction {
    sa_handler: usize,
    sa_mask: [u64; 16],
    sa_flags: c_int,
    sa_restorer: usize,
}

extern "C" {
    fn isatty(fd: c_int) -> c_int;
    fn tcgetattr(fd: c_int, termios_p: *mut Termios) -> c_int;
    fn tcsetattr(fd: c_int, optional_actions: c_int, termios_p: *const Termios) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn sigaction(signum: c_int, act: *const SigAction, oldact: *mut SigAction) -> c_int;
    fn sigemptyset(set: *mut [u64; 16]) -> c_int;
}

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static RESIZED: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_interrupt(_sig: c_int) {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

extern "C" fn handle_winch(_sig: c_int) {
    RESIZED.store(true, Ordering::SeqCst);
}

pub fn install_signal_handlers() {
    INTERRUPTED.store(false, Ordering::SeqCst);
    RESIZED.store(false, Ordering::SeqCst);

    unsafe {
        let mut mask = [0u64; 16];
        sigemptyset(&mut mask);

        let sa_int = SigAction {
            sa_handler: handle_interrupt as *const () as usize,
            sa_mask: mask,
            sa_flags: 0,
            sa_restorer: 0,
        };
        sigaction(SIGINT, &sa_int, std::ptr::null_mut());
        sigaction(SIGTERM, &sa_int, std::ptr::null_mut());

        let sa_winch = SigAction {
            sa_handler: handle_winch as *const () as usize,
            sa_mask: mask,
            sa_flags: 0,
            sa_restorer: 0,
        };
        sigaction(SIGWINCH, &sa_winch, std::ptr::null_mut());
    }
}

pub fn is_interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

pub fn take_resized() -> bool {
    RESIZED.swap(false, Ordering::SeqCst)
}

pub fn stdout_is_tty() -> bool {
    unsafe { isatty(STDOUT_FILENO) == 1 }
}

pub fn stdin_is_tty() -> bool {
    unsafe { isatty(STDIN_FILENO) == 1 }
}

pub fn terminal_size() -> (u16, u16) {
    let mut ws = Winsize::default();
    let rc = unsafe { ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut ws as *mut Winsize) };
    if rc == 0 && ws.ws_col > 0 && ws.ws_row > 0 {
        (ws.ws_col, ws.ws_row)
    } else {
        (96, 30)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSupport {
    None,
    Ansi16,
    Ansi256,
    TrueColor,
}

impl ColorSupport {
    pub fn detect() -> Self {
        if let Some(nc) = env::var_os("NO_COLOR") {
            if !nc.is_empty() {
                return Self::None;
            }
        }
        let colorterm = env::var("COLORTERM").unwrap_or_default().to_lowercase();
        if colorterm.contains("truecolor") || colorterm.contains("24bit") {
            return Self::TrueColor;
        }
        let term = env::var("TERM").unwrap_or_default().to_lowercase();
        if term == "dumb" {
            return Self::None;
        }
        if term.contains("direct")
            || term.contains("kitty")
            || term.contains("alacritty")
            || term.contains("wezterm")
            || term.contains("foot")
            || term.contains("ghostty")
        {
            return Self::TrueColor;
        }
        if term.contains("256color") {
            return Self::Ansi256;
        }
        if term.is_empty() || term == "linux" {
            return Self::Ansi16;
        }
        Self::Ansi256
    }

    pub fn fg_rgb(self, r: u8, g: u8, b: u8) -> String {
        match self {
            Self::None => String::new(),
            Self::TrueColor => format!("\x1b[38;2;{r};{g};{b}m"),
            Self::Ansi256 => format!("\x1b[38;5;{}m", rgb_to_ansi256(r, g, b)),
            Self::Ansi16 => format!("\x1b[{}m", rgb_to_ansi16(r, g, b)),
        }
    }

    pub fn reset(self) -> &'static str {
        match self {
            Self::None => "",
            _ => "\x1b[0m",
        }
    }

    pub fn bold(self) -> &'static str {
        match self {
            Self::None => "",
            _ => "\x1b[1m",
        }
    }

    #[allow(dead_code)]
    pub fn dim(self) -> &'static str {
        match self {
            Self::None => "",
            _ => "\x1b[2m",
        }
    }
}

fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    if r == g && g == b {
        if r < 8 {
            return 16;
        }
        if r > 248 {
            return 231;
        }
        return (((r as u16 - 8) * 24) / 247) as u8 + 232;
    }
    let to_cube = |c: u8| -> u8 {
        if c < 48 {
            0
        } else if c < 115 {
            1
        } else {
            ((c - 35) / 40).min(5)
        }
    };
    16 + 36 * to_cube(r) + 6 * to_cube(g) + to_cube(b)
}

fn rgb_to_ansi16(r: u8, g: u8, b: u8) -> u8 {
    let bright = r > 170 || g > 170 || b > 170;
    let code = match (r > 100, g > 100, b > 100) {
        (false, false, false) => 30,
        (true, false, false) => 31,
        (false, true, false) => 32,
        (true, true, false) => 33,
        (false, false, true) => 34,
        (true, false, true) => 35,
        (false, true, true) => 36,
        (true, true, true) => 37,
    };
    if bright && code != 30 {
        code + 60
    } else if !bright && code == 30 && (r > 40 || g > 40 || b > 40) {
        90
    } else {
        code
    }
}

pub struct TerminalGuard {
    orig: Option<Termios>,
    alt_screen: bool,
}

impl TerminalGuard {
    pub fn enter_raw() -> io::Result<Self> {
        let mut orig = std::mem::MaybeUninit::<Termios>::uninit();
        let has_tty = stdin_is_tty() && stdout_is_tty();
        let saved = if has_tty && unsafe { tcgetattr(STDIN_FILENO, orig.as_mut_ptr()) } == 0 {
            let orig_val = unsafe { orig.assume_init() };
            let mut raw = orig_val;
            raw.c_iflag &= !(IXON | ICRNL | BRKINT | INPCK | ISTRIP);
            raw.c_lflag &= !(ICANON | ECHO | ISIG | IEXTEN);
            raw.c_cc[VMIN] = 0;
            raw.c_cc[VTIME] = 0;
            unsafe {
                tcsetattr(STDIN_FILENO, TCSAFLUSH, &raw);
            }
            Some(orig_val)
        } else {
            None
        };

        let mut out = io::stdout().lock();
        out.write_all(b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H")?;
        out.flush()?;

        Ok(Self {
            orig: saved,
            alt_screen: true,
        })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if self.alt_screen {
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l");
            let _ = out.flush();
        }
        if let Some(ref orig) = self.orig {
            unsafe {
                tcsetattr(STDIN_FILENO, TCSANOW, orig);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    Quit,
    CtrlC,
    Replace,
    Yes,
    No,
    Digit(u8),
    Other,
}

pub fn poll_events(extra_fd: Option<c_int>, timeout_ms: c_int) -> (bool, bool) {
    let mut fds = [
        PollFd {
            fd: STDIN_FILENO,
            events: POLLIN,
            revents: 0,
        },
        PollFd {
            fd: extra_fd.unwrap_or(-1),
            events: POLLIN,
            revents: 0,
        },
    ];
    let nfds = if extra_fd.is_some() { 2 } else { 1 };
    let rc = unsafe { poll(fds.as_mut_ptr(), nfds, timeout_ms) };
    if rc <= 0 {
        return (false, false);
    }
    let stdin_ready = (fds[0].revents & POLLIN) != 0;
    let extra_ready = extra_fd.is_some() && (fds[1].revents & (POLLIN | 0x0010 | 0x0008)) != 0;
    (stdin_ready, extra_ready)
}

pub fn read_key() -> Option<Key> {
    if !stdin_is_tty() {
        return None;
    }
    let mut buf = [0u8; 16];
    let n = unsafe { read(STDIN_FILENO, buf.as_mut_ptr() as *mut c_void, buf.len()) };
    if n <= 0 {
        return None;
    }
    let n = n as usize;
    if buf[0] == 0x1b {
        if n == 1 {
            // Brief wait for remainder of escape sequence.
            let (ready, _) = poll_events(None, 20);
            if ready {
                let extra = unsafe {
                    read(
                        STDIN_FILENO,
                        buf[1..].as_mut_ptr() as *mut c_void,
                        buf.len() - 1,
                    )
                };
                if extra > 0 {
                    return Some(decode_esc_sequence(&buf[..1 + extra as usize]));
                }
            }
            return Some(Key::Esc);
        }
        return Some(decode_esc_sequence(&buf[..n]));
    }

    Some(match buf[0] {
        0x03 => Key::CtrlC,
        b'\r' | b'\n' => Key::Enter,
        b'q' | b'Q' => Key::Quit,
        b'k' | b'K' => Key::Up,
        b'j' | b'J' => Key::Down,
        b'h' | b'H' => Key::Left,
        b'l' | b'L' => Key::Right,
        b'r' | b'R' => Key::Replace,
        b'o' | b'O' | b'y' | b'Y' => Key::Yes,
        b'n' | b'N' => Key::No,
        b'1'..=b'9' => Key::Digit(buf[0] - b'0'),
        b'0' => Key::Digit(10),
        _ => Key::Other,
    })
}

fn decode_esc_sequence(seq: &[u8]) -> Key {
    if seq.len() >= 3 && (seq[1] == b'[' || seq[1] == b'O') {
        match seq[2] {
            b'A' => return Key::Up,
            b'B' => return Key::Down,
            b'C' => return Key::Right,
            b'D' => return Key::Left,
            _ => {}
        }
    }
    Key::Esc
}

pub fn write_frame(frame: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(frame.as_bytes())?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn verify_termios_and_sigaction_layout() {
        assert_eq!(size_of::<Termios>(), 60);
        assert_eq!(align_of::<Termios>(), 4);
        assert_eq!(offset_of!(Termios, c_iflag), 0);
        assert_eq!(offset_of!(Termios, c_oflag), 4);
        assert_eq!(offset_of!(Termios, c_cflag), 8);
        assert_eq!(offset_of!(Termios, c_lflag), 12);
        assert_eq!(offset_of!(Termios, c_line), 16);
        assert_eq!(offset_of!(Termios, c_cc), 17);
        assert_eq!(offset_of!(Termios, c_ispeed), 52);
        assert_eq!(offset_of!(Termios, c_ospeed), 56);

        assert_eq!(size_of::<SigAction>(), 152);
        assert_eq!(align_of::<SigAction>(), 8);
        assert_eq!(offset_of!(SigAction, sa_handler), 0);
        assert_eq!(offset_of!(SigAction, sa_mask), 8);
        assert_eq!(offset_of!(SigAction, sa_flags), 136);
        assert_eq!(offset_of!(SigAction, sa_restorer), 144);
    }

    #[test]
    fn ansi256_mapping_bounds() {
        assert_eq!(rgb_to_ansi256(0, 0, 0), 16);
        assert_eq!(rgb_to_ansi256(255, 255, 255), 231);
        let c = rgb_to_ansi256(46, 229, 157);
        assert!(c >= 16);
    }
}
