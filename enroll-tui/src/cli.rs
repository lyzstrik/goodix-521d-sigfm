use std::env;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FingerInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub short: &'static str,
    pub key_num: u8,
}

pub const FINGERS: [FingerInfo; 10] = [
    FingerInfo {
        id: "left-little-finger",
        label: "Left little",
        short: "Little",
        key_num: 1,
    },
    FingerInfo {
        id: "left-ring-finger",
        label: "Left ring",
        short: "Ring",
        key_num: 2,
    },
    FingerInfo {
        id: "left-middle-finger",
        label: "Left middle",
        short: "Middle",
        key_num: 3,
    },
    FingerInfo {
        id: "left-index-finger",
        label: "Left index",
        short: "Index",
        key_num: 4,
    },
    FingerInfo {
        id: "left-thumb",
        label: "Left thumb",
        short: "Thumb",
        key_num: 5,
    },
    FingerInfo {
        id: "right-thumb",
        label: "Right thumb",
        short: "Thumb",
        key_num: 6,
    },
    FingerInfo {
        id: "right-index-finger",
        label: "Right index",
        short: "Index",
        key_num: 7,
    },
    FingerInfo {
        id: "right-middle-finger",
        label: "Right middle",
        short: "Middle",
        key_num: 8,
    },
    FingerInfo {
        id: "right-ring-finger",
        label: "Right ring",
        short: "Ring",
        key_num: 9,
    },
    FingerInfo {
        id: "right-little-finger",
        label: "Right little",
        short: "Little",
        key_num: 0,
    },
];

pub fn find_finger(name: &str) -> Option<&'static FingerInfo> {
    FINGERS.iter().find(|f| f.id == name)
}

pub fn finger_label(name: &str) -> &str {
    if name == "any" {
        return "Any finger";
    }
    find_finger(name).map_or(name, |f| f.label)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliAction {
    Run,
    Help,
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliArgs {
    pub action: CliAction,
    pub finger: Option<String>,
    pub user: String,
    pub user_explicit: bool,
    pub replace: bool,
    pub delete_all: bool,
    pub verify: bool,
}

extern "C" {
    fn geteuid() -> u32;
}

pub fn resolve_default_user(euid: u32, sudo_user: Option<&str>) -> String {
    if euid == 0 {
        if let Some(su) = sudo_user {
            if !su.is_empty() {
                return su.to_string();
            }
        }
    }
    String::new()
}

pub fn current_euid() -> u32 {
    unsafe { geteuid() }
}

impl CliArgs {
    pub fn parse() -> Result<Self, String> {
        let args: Vec<String> = env::args().skip(1).collect();
        let euid = current_euid();
        let sudo_user = env::var("SUDO_USER").ok();
        Self::parse_from(&args, euid, sudo_user.as_deref())
    }

    pub fn parse_from(args: &[String], euid: u32, sudo_user: Option<&str>) -> Result<Self, String> {
        let mut finger: Option<String> = None;
        let mut explicit_user: Option<String> = None;
        let mut replace = false;
        let mut delete_all = false;
        let mut verify = false;

        let mut i = 0;
        while i < args.len() {
            let arg = args[i].as_str();
            if arg == "-h" || arg == "--help" {
                return Ok(Self {
                    action: CliAction::Help,
                    finger: None,
                    user: String::new(),
                    user_explicit: false,
                    replace: false,
                    delete_all: false,
                    verify: false,
                });
            } else if arg == "-V" || arg == "--version" {
                return Ok(Self {
                    action: CliAction::Version,
                    finger: None,
                    user: String::new(),
                    user_explicit: false,
                    replace: false,
                    delete_all: false,
                    verify: false,
                });
            } else if arg == "--finger" {
                i += 1;
                if i >= args.len() {
                    return Err("--finger requires a finger name.".to_string());
                }
                finger = Some(args[i].clone());
            } else if let Some(val) = arg.strip_prefix("--finger=") {
                if val.is_empty() {
                    return Err("--finger= requires a finger name.".to_string());
                }
                finger = Some(val.to_string());
            } else if arg == "--user" {
                i += 1;
                if i >= args.len() {
                    return Err("--user requires a username.".to_string());
                }
                explicit_user = Some(args[i].clone());
            } else if let Some(val) = arg.strip_prefix("--user=") {
                explicit_user = Some(val.to_string());
            } else if arg == "--replace" {
                replace = true;
            } else if arg == "--delete-all" {
                delete_all = true;
            } else if arg == "--verify" {
                verify = true;
            } else {
                return Err(format!("Unknown option: {arg} (try --help)"));
            }
            i += 1;
        }

        if let Some(ref f) = finger {
            if f == "any" {
                if !verify {
                    return Err(
                        "Finger 'any' is only valid with --verify (e.g. --verify --finger any)."
                            .to_string(),
                    );
                }
            } else if find_finger(f).is_none() {
                return Err(format!(
                    "Invalid finger name: '{f}'. Valid values: left-thumb, left-index-finger, ..., right-index-finger, etc."
                ));
            }
        }

        if verify && (replace || delete_all) {
            return Err("--replace and --delete-all only apply to enrollment.".to_string());
        }

        let user_explicit = explicit_user.is_some();
        let user = match explicit_user {
            Some(u) => u,
            None => resolve_default_user(euid, sudo_user),
        };

        Ok(Self {
            action: CliAction::Run,
            finger,
            user,
            user_explicit,
            replace,
            delete_all,
            verify,
        })
    }
}

pub fn help_text() -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "goodix521d-enroll {VERSION} — Fingerprint enrollment assistant (Goodix 27c6:521d)\n\n"
    ));
    out.push_str("USAGE:\n");
    out.push_str("  goodix521d-enroll [OPTIONS]\n\n");
    out.push_str("OPTIONS:\n");
    out.push_str("  --finger <name>  Finger to enroll or verify (interactive picker if omitted)\n");
    out.push_str("  --user <name>    Target username (defaults to current user or $SUDO_USER)\n");
    out.push_str("  --replace        Delete existing print for the selected finger first\n");
    out.push_str("  --delete-all     Delete all prints for the user before enrolling\n");
    out.push_str("  --verify         Verify an enrolled fingerprint instead of enrolling\n");
    out.push_str("  -h, --help       Show this help message\n");
    out.push_str("  -V, --version    Show version\n\n");
    out.push_str("VALID FINGERS:\n");
    out.push_str("  left-little-finger, left-ring-finger, left-middle-finger, left-index-finger, left-thumb,\n");
    out.push_str("  right-thumb, right-index-finger, right-middle-finger, right-ring-finger, right-little-finger\n");
    out.push_str("  (plus 'any' with --verify)\n\n");
    out.push_str("EXAMPLES:\n");
    out.push_str("  goodix521d-enroll\n");
    out.push_str("  goodix521d-enroll --finger right-index-finger --replace\n");
    out.push_str("  sudo goodix521d-enroll --finger right-index-finger\n");
    out.push_str("  goodix521d-enroll --verify\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn sudo_user_resolution() {
        assert_eq!(resolve_default_user(1000, Some("alice")), "");
        assert_eq!(resolve_default_user(0, Some("alice")), "alice");
        assert_eq!(resolve_default_user(0, Some("")), "");
        assert_eq!(resolve_default_user(0, None), "");
    }

    #[test]
    fn parse_defaults_and_sudo() {
        let parsed = CliArgs::parse_from(&s(&[]), 0, Some("lyzi")).unwrap();
        assert_eq!(parsed.action, CliAction::Run);
        assert_eq!(parsed.user, "lyzi");
        assert!(!parsed.user_explicit);
        assert_eq!(parsed.finger, None);
        assert!(!parsed.verify);
    }

    #[test]
    fn parse_explicit_user_overrides_sudo() {
        let parsed = CliArgs::parse_from(
            &s(&["--user", "bob", "--finger=right-index-finger", "--replace"]),
            0,
            Some("lyzi"),
        )
        .unwrap();
        assert_eq!(parsed.user, "bob");
        assert!(parsed.user_explicit);
        assert_eq!(parsed.finger.as_deref(), Some("right-index-finger"));
        assert!(parsed.replace);
    }

    #[test]
    fn parse_verify_any_allowed_only_with_verify() {
        let err = CliArgs::parse_from(&s(&["--finger", "any"]), 1000, None).unwrap_err();
        assert!(err.contains("any"));
        let ok = CliArgs::parse_from(&s(&["--verify", "--finger", "any"]), 1000, None).unwrap();
        assert!(ok.verify);
        assert_eq!(ok.finger.as_deref(), Some("any"));
    }

    #[test]
    fn parse_rejects_invalid_finger_and_flags() {
        assert!(CliArgs::parse_from(&s(&["--finger", "middle-toe"]), 1000, None).is_err());
        assert!(CliArgs::parse_from(&s(&["--verify", "--replace"]), 1000, None).is_err());
        assert!(CliArgs::parse_from(&s(&["--unknown"]), 1000, None).is_err());
    }

    #[test]
    fn parse_help_and_version() {
        let h = CliArgs::parse_from(&s(&["--help"]), 1000, None).unwrap();
        assert_eq!(h.action, CliAction::Help);
        let v = CliArgs::parse_from(&s(&["--version"]), 1000, None).unwrap();
        assert_eq!(v.action, CliAction::Version);
    }
}
