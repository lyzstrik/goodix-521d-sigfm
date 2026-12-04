use std::ffi::{CStr, CString};
use std::fmt;
use std::os::raw::{c_char, c_int, c_void};

#[allow(non_camel_case_types)]
pub type dbus_bool_t = u32;

const DBUS_BUS_SYSTEM: c_int = 1;

const DBUS_TYPE_INVALID: c_int = 0;
const DBUS_TYPE_BOOLEAN: c_int = b'b' as c_int;
const DBUS_TYPE_INT32: c_int = b'i' as c_int;
const DBUS_TYPE_STRING: c_int = b's' as c_int;
const DBUS_TYPE_OBJECT_PATH: c_int = b'o' as c_int;
const DBUS_TYPE_ARRAY: c_int = b'a' as c_int;
const DBUS_TYPE_VARIANT: c_int = b'v' as c_int;
const DBUS_TYPE_DICT_ENTRY: c_int = b'e' as c_int;

const DBUS_MESSAGE_TYPE_ERROR: c_int = 3;
const DBUS_MESSAGE_TYPE_SIGNAL: c_int = 4;

pub const FPRINT_SERVICE: &str = "net.reactivated.Fprint";
pub const FPRINT_MANAGER_PATH: &str = "/net/reactivated/Fprint/Manager";
pub const FPRINT_MANAGER_IFACE: &str = "net.reactivated.Fprint.Manager";
pub const FPRINT_DEVICE_IFACE: &str = "net.reactivated.Fprint.Device";
pub const DBUS_PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";

#[repr(C)]
struct DBusConnection {
    _private: [u8; 0],
}

#[repr(C)]
struct DBusMessage {
    _private: [u8; 0],
}

#[repr(C)]
pub struct DBusError {
    pub name: *const c_char,
    pub message: *const c_char,
    dummy: u32,
    padding1: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DBusMessageIter {
    dummy1: *mut c_void,
    dummy2: *mut c_void,
    dummy3: u32,
    dummy4: c_int,
    dummy5: c_int,
    dummy6: c_int,
    dummy7: c_int,
    dummy8: c_int,
    dummy9: c_int,
    dummy10: c_int,
    dummy11: c_int,
    pad1: c_int,
    pad2: *mut c_void,
    pad3: *mut c_void,
}

impl Default for DBusMessageIter {
    fn default() -> Self {
        Self {
            dummy1: std::ptr::null_mut(),
            dummy2: std::ptr::null_mut(),
            dummy3: 0,
            dummy4: 0,
            dummy5: 0,
            dummy6: 0,
            dummy7: 0,
            dummy8: 0,
            dummy9: 0,
            dummy10: 0,
            dummy11: 0,
            pad1: 0,
            pad2: std::ptr::null_mut(),
            pad3: std::ptr::null_mut(),
        }
    }
}

extern "C" {
    fn dbus_error_init(error: *mut DBusError);
    fn dbus_error_free(error: *mut DBusError);
    fn dbus_error_is_set(error: *const DBusError) -> dbus_bool_t;

    fn dbus_bus_get(bus_type: c_int, error: *mut DBusError) -> *mut DBusConnection;
    fn dbus_bus_add_match(
        connection: *mut DBusConnection,
        rule: *const c_char,
        error: *mut DBusError,
    );
    fn dbus_bus_remove_match(
        connection: *mut DBusConnection,
        rule: *const c_char,
        error: *mut DBusError,
    );

    fn dbus_connection_unref(connection: *mut DBusConnection);
    fn dbus_connection_set_exit_on_disconnect(
        connection: *mut DBusConnection,
        exit_on_disconnect: dbus_bool_t,
    );
    fn dbus_connection_flush(connection: *mut DBusConnection);
    fn dbus_connection_send_with_reply_and_block(
        connection: *mut DBusConnection,
        message: *mut DBusMessage,
        timeout_milliseconds: c_int,
        error: *mut DBusError,
    ) -> *mut DBusMessage;
    fn dbus_connection_read_write(
        connection: *mut DBusConnection,
        timeout_milliseconds: c_int,
    ) -> dbus_bool_t;
    fn dbus_connection_pop_message(connection: *mut DBusConnection) -> *mut DBusMessage;
    fn dbus_connection_get_unix_fd(connection: *mut DBusConnection, fd: *mut c_int) -> dbus_bool_t;
    fn dbus_connection_get_is_connected(connection: *mut DBusConnection) -> dbus_bool_t;

    fn dbus_message_new_method_call(
        bus_name: *const c_char,
        path: *const c_char,
        iface: *const c_char,
        method: *const c_char,
    ) -> *mut DBusMessage;
    fn dbus_message_unref(message: *mut DBusMessage);
    fn dbus_message_get_type(message: *mut DBusMessage) -> c_int;
    fn dbus_message_is_signal(
        message: *mut DBusMessage,
        iface: *const c_char,
        signal_name: *const c_char,
    ) -> dbus_bool_t;
    fn dbus_message_has_path(message: *mut DBusMessage, object_path: *const c_char) -> dbus_bool_t;
    fn dbus_set_error_from_message(error: *mut DBusError, message: *mut DBusMessage)
        -> dbus_bool_t;

    fn dbus_message_iter_init_append(message: *mut DBusMessage, iter: *mut DBusMessageIter);
    fn dbus_message_iter_append_basic(
        iter: *mut DBusMessageIter,
        arg_type: c_int,
        value: *const c_void,
    ) -> dbus_bool_t;
    fn dbus_message_iter_init(message: *mut DBusMessage, iter: *mut DBusMessageIter)
        -> dbus_bool_t;
    fn dbus_message_iter_next(iter: *mut DBusMessageIter) -> dbus_bool_t;
    fn dbus_message_iter_get_arg_type(iter: *mut DBusMessageIter) -> c_int;
    fn dbus_message_iter_get_element_type(iter: *mut DBusMessageIter) -> c_int;
    fn dbus_message_iter_recurse(iter: *mut DBusMessageIter, sub: *mut DBusMessageIter);
    fn dbus_message_iter_get_basic(iter: *mut DBusMessageIter, value: *mut c_void);
}

#[derive(Debug, Clone)]
pub enum FprintError {
    PermissionDenied(String),
    NoSuchDevice(String),
    AlreadyInUse(String),
    NoEnrolledPrints(String),
    FingerAlreadyEnrolled(String),
    ServiceUnavailable(String),
    Disconnected(String),
    Dbus { name: String, message: String },
    InvalidInput(String),
}

impl fmt::Display for FprintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PermissionDenied(m) => write!(f, "Permission denied: {m}"),
            Self::NoSuchDevice(m) => write!(f, "No reader detected: {m}"),
            Self::AlreadyInUse(m) => write!(f, "Reader already in use: {m}"),
            Self::NoEnrolledPrints(m) => write!(f, "No enrolled fingerprints: {m}"),
            Self::FingerAlreadyEnrolled(m) => write!(f, "Finger already enrolled: {m}"),
            Self::ServiceUnavailable(m) => write!(f, "fprintd service unavailable: {m}"),
            Self::Disconnected(m) => write!(f, "D-Bus connection lost: {m}"),
            Self::Dbus { name, message } => write!(f, "{name}: {message}"),
            Self::InvalidInput(m) => write!(f, "Invalid input: {m}"),
        }
    }
}

struct DbusErr(DBusError);

impl DbusErr {
    fn new() -> Self {
        let mut raw = std::mem::MaybeUninit::<DBusError>::uninit();
        unsafe {
            dbus_error_init(raw.as_mut_ptr());
            Self(raw.assume_init())
        }
    }

    fn is_set(&self) -> bool {
        unsafe { dbus_error_is_set(&self.0) != 0 }
    }

    fn into_fprint_error(self) -> FprintError {
        let name = ptr_to_string(self.0.name);
        let msg = ptr_to_string(self.0.message);
        classify_dbus_error(&name, &msg)
    }
}

impl Drop for DbusErr {
    fn drop(&mut self) {
        unsafe {
            dbus_error_free(&mut self.0);
        }
    }
}

fn classify_dbus_error(name: &str, message: &str) -> FprintError {
    let msg = if message.is_empty() {
        name.to_string()
    } else {
        message.to_string()
    };
    if name == "net.reactivated.Fprint.Error.PermissionDenied"
        || name == "org.freedesktop.DBus.Error.AccessDenied"
        || name == "org.freedesktop.PolicyKit1.Error.NotAuthorized"
    {
        FprintError::PermissionDenied(msg)
    } else if name == "net.reactivated.Fprint.Error.NoSuchDevice" {
        FprintError::NoSuchDevice(msg)
    } else if name == "net.reactivated.Fprint.Error.AlreadyInUse"
        || name == "net.reactivated.Fprint.Error.ClaimDevice"
    {
        FprintError::AlreadyInUse(msg)
    } else if name == "net.reactivated.Fprint.Error.NoEnrolledPrints" {
        FprintError::NoEnrolledPrints(msg)
    } else if name == "net.reactivated.Fprint.Error.FingerAlreadyEnrolled" {
        FprintError::FingerAlreadyEnrolled(msg)
    } else if name == "org.freedesktop.DBus.Error.ServiceUnknown"
        || name == "org.freedesktop.DBus.Error.NameHasNoOwner"
        || name == "org.freedesktop.DBus.Error.FileNotFound"
        || name == "org.freedesktop.DBus.Error.NoServer"
        || name.starts_with("org.freedesktop.DBus.Error.Spawn.")
    {
        FprintError::ServiceUnavailable(msg)
    } else if name == "org.freedesktop.DBus.Error.Disconnected" {
        FprintError::Disconnected(msg)
    } else {
        FprintError::Dbus {
            name: name.to_string(),
            message: msg,
        }
    }
}

struct Msg(*mut DBusMessage);

impl Msg {
    fn new_method_call(
        dest: &str,
        path: &str,
        iface: &str,
        method: &str,
    ) -> Result<Self, FprintError> {
        let c_dest = to_cstring(dest)?;
        let c_path = to_cstring(path)?;
        let c_iface = to_cstring(iface)?;
        let c_method = to_cstring(method)?;
        let ptr = unsafe {
            dbus_message_new_method_call(
                c_dest.as_ptr(),
                c_path.as_ptr(),
                c_iface.as_ptr(),
                c_method.as_ptr(),
            )
        };
        if ptr.is_null() {
            return Err(FprintError::InvalidInput(
                "Failed to allocate D-Bus message".to_string(),
            ));
        }
        Ok(Self(ptr))
    }

    fn append_strings(&mut self, args: &[&str]) -> Result<(), FprintError> {
        let mut iter = DBusMessageIter::default();
        unsafe { dbus_message_iter_init_append(self.0, &mut iter) };
        for s in args {
            let cs = to_cstring(s)?;
            let ptr = cs.as_ptr();
            let ok = unsafe {
                dbus_message_iter_append_basic(
                    &mut iter,
                    DBUS_TYPE_STRING,
                    &ptr as *const *const c_char as *const c_void,
                )
            };
            if ok == 0 {
                return Err(FprintError::InvalidInput(
                    "Failed to append D-Bus argument".to_string(),
                ));
            }
        }
        Ok(())
    }
}

impl Drop for Msg {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { dbus_message_unref(self.0) };
        }
    }
}

fn to_cstring(s: &str) -> Result<CString, FprintError> {
    CString::new(s)
        .map_err(|_| FprintError::InvalidInput(format!("Invalid string (NUL byte): {s:?}")))
}

fn ptr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }
}

#[derive(Debug, Clone)]
pub enum FprintEvent {
    EnrollStatus {
        result: String,
        done: bool,
    },
    VerifyStatus {
        result: String,
        done: bool,
    },
    VerifyFingerSelected(String),
    PropertiesChanged {
        finger_present: Option<bool>,
        finger_needed: Option<bool>,
        num_enroll_stages: Option<i32>,
    },
    Disconnected,
}

pub struct FprintClient {
    conn: *mut DBusConnection,
}

impl FprintClient {
    pub fn connect() -> Result<Self, FprintError> {
        let mut err = DbusErr::new();
        let conn = unsafe { dbus_bus_get(DBUS_BUS_SYSTEM, &mut err.0) };
        if conn.is_null() || err.is_set() {
            return Err(err.into_fprint_error());
        }
        unsafe {
            dbus_connection_set_exit_on_disconnect(conn, 0);
        }
        Ok(Self { conn })
    }

    fn call_with_timeout(
        &self,
        path: &str,
        iface: &str,
        method: &str,
        args: &[&str],
        timeout_ms: c_int,
    ) -> Result<Msg, FprintError> {
        let mut msg = Msg::new_method_call(FPRINT_SERVICE, path, iface, method)?;
        if !args.is_empty() {
            msg.append_strings(args)?;
        }
        let mut err = DbusErr::new();
        let reply = unsafe {
            dbus_connection_send_with_reply_and_block(self.conn, msg.0, timeout_ms, &mut err.0)
        };
        if reply.is_null() || err.is_set() {
            return Err(err.into_fprint_error());
        }
        let reply_msg = Msg(reply);
        if unsafe { dbus_message_get_type(reply_msg.0) } == DBUS_MESSAGE_TYPE_ERROR {
            let mut m_err = DbusErr::new();
            unsafe { dbus_set_error_from_message(&mut m_err.0, reply_msg.0) };
            return Err(m_err.into_fprint_error());
        }
        Ok(reply_msg)
    }

    fn call(
        &self,
        path: &str,
        iface: &str,
        method: &str,
        args: &[&str],
    ) -> Result<Msg, FprintError> {
        self.call_with_timeout(path, iface, method, args, -1)
    }

    pub fn get_default_device(&self) -> Result<String, FprintError> {
        let reply = self.call(
            FPRINT_MANAGER_PATH,
            FPRINT_MANAGER_IFACE,
            "GetDefaultDevice",
            &[],
        )?;
        let mut iter = DBusMessageIter::default();
        if unsafe { dbus_message_iter_init(reply.0, &mut iter) } == 0 {
            return Err(FprintError::NoSuchDevice(
                "Empty GetDefaultDevice reply".to_string(),
            ));
        }
        let arg_type = unsafe { dbus_message_iter_get_arg_type(&mut iter) };
        if arg_type != DBUS_TYPE_OBJECT_PATH && arg_type != DBUS_TYPE_STRING {
            return Err(FprintError::NoSuchDevice(
                "Unexpected D-Bus path type".to_string(),
            ));
        }
        let mut ptr: *const c_char = std::ptr::null();
        unsafe { dbus_message_iter_get_basic(&mut iter, &mut ptr as *mut _ as *mut c_void) };
        let path = ptr_to_string(ptr);
        if path.is_empty() {
            return Err(FprintError::NoSuchDevice("Empty reader path".to_string()));
        }
        Ok(path)
    }

    pub fn list_enrolled_fingers(
        &self,
        dev_path: &str,
        username: &str,
    ) -> Result<Vec<String>, FprintError> {
        let reply = match self.call(
            dev_path,
            FPRINT_DEVICE_IFACE,
            "ListEnrolledFingers",
            &[username],
        ) {
            Ok(r) => r,
            Err(FprintError::NoEnrolledPrints(_)) => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut iter = DBusMessageIter::default();
        if unsafe { dbus_message_iter_init(reply.0, &mut iter) } == 0 {
            return Ok(Vec::new());
        }
        if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_ARRAY {
            return Ok(Vec::new());
        }
        let mut sub = DBusMessageIter::default();
        unsafe { dbus_message_iter_recurse(&mut iter, &mut sub) };
        let mut fingers = Vec::new();
        while unsafe { dbus_message_iter_get_arg_type(&mut sub) } == DBUS_TYPE_STRING {
            let mut ptr: *const c_char = std::ptr::null();
            unsafe { dbus_message_iter_get_basic(&mut sub, &mut ptr as *mut _ as *mut c_void) };
            let name = ptr_to_string(ptr);
            if !name.is_empty() {
                fingers.push(name);
            }
            unsafe { dbus_message_iter_next(&mut sub) };
        }
        Ok(fingers)
    }

    fn get_property_variant(&self, dev_path: &str, prop: &str) -> Result<Msg, FprintError> {
        self.call(
            dev_path,
            DBUS_PROPS_IFACE,
            "Get",
            &[FPRINT_DEVICE_IFACE, prop],
        )
    }

    pub fn get_device_name(&self, dev_path: &str) -> Option<String> {
        let reply = self.get_property_variant(dev_path, "name").ok()?;
        let mut iter = DBusMessageIter::default();
        if unsafe { dbus_message_iter_init(reply.0, &mut iter) } == 0 {
            return None;
        }
        if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_VARIANT {
            return None;
        }
        let mut var = DBusMessageIter::default();
        unsafe { dbus_message_iter_recurse(&mut iter, &mut var) };
        if unsafe { dbus_message_iter_get_arg_type(&mut var) } != DBUS_TYPE_STRING {
            return None;
        }
        let mut ptr: *const c_char = std::ptr::null();
        unsafe { dbus_message_iter_get_basic(&mut var, &mut ptr as *mut _ as *mut c_void) };
        let val = ptr_to_string(ptr);
        if val.is_empty() {
            None
        } else {
            Some(val)
        }
    }

    pub fn get_num_enroll_stages(&self, dev_path: &str) -> Option<i32> {
        let reply = self
            .get_property_variant(dev_path, "num-enroll-stages")
            .ok()?;
        let mut iter = DBusMessageIter::default();
        if unsafe { dbus_message_iter_init(reply.0, &mut iter) } == 0 {
            return None;
        }
        if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_VARIANT {
            return None;
        }
        let mut var = DBusMessageIter::default();
        unsafe { dbus_message_iter_recurse(&mut iter, &mut var) };
        if unsafe { dbus_message_iter_get_arg_type(&mut var) } != DBUS_TYPE_INT32 {
            return None;
        }
        let mut val: i32 = 0;
        unsafe { dbus_message_iter_get_basic(&mut var, &mut val as *mut i32 as *mut c_void) };
        if val > 0 {
            Some(val)
        } else {
            None
        }
    }

    pub fn get_prop_bool(&self, dev_path: &str, prop: &str) -> Option<bool> {
        let reply = self.get_property_variant(dev_path, prop).ok()?;
        let mut iter = DBusMessageIter::default();
        if unsafe { dbus_message_iter_init(reply.0, &mut iter) } == 0 {
            return None;
        }
        if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_VARIANT {
            return None;
        }
        let mut var = DBusMessageIter::default();
        unsafe { dbus_message_iter_recurse(&mut iter, &mut var) };
        if unsafe { dbus_message_iter_get_arg_type(&mut var) } != DBUS_TYPE_BOOLEAN {
            return None;
        }
        let mut val: dbus_bool_t = 0;
        unsafe {
            dbus_message_iter_get_basic(&mut var, &mut val as *mut dbus_bool_t as *mut c_void)
        };
        Some(val != 0)
    }

    pub fn claim_device<'a>(
        &'a self,
        dev_path: &str,
        username: &str,
    ) -> Result<DeviceClaimGuard<'a>, FprintError> {
        self.call(dev_path, FPRINT_DEVICE_IFACE, "Claim", &[username])?;

        let rule_dev = format!("type='signal',interface='{FPRINT_DEVICE_IFACE}',path='{dev_path}'");
        let rule_props = format!(
            "type='signal',interface='{DBUS_PROPS_IFACE}',member='PropertiesChanged',path='{dev_path}'"
        );
        let mut rules = Vec::new();
        for rule in [rule_dev, rule_props] {
            if let Ok(c_rule) = to_cstring(&rule) {
                let mut err = DbusErr::new();
                unsafe { dbus_bus_add_match(self.conn, c_rule.as_ptr(), &mut err.0) };
                if !err.is_set() {
                    rules.push(rule);
                }
            }
        }
        unsafe { dbus_connection_flush(self.conn) };

        Ok(DeviceClaimGuard {
            client: self,
            dev_path: dev_path.to_string(),
            claimed: true,
            active_op: ActiveOp::None,
            match_rules: rules,
        })
    }
}

impl Drop for FprintClient {
    fn drop(&mut self) {
        if !self.conn.is_null() {
            unsafe {
                dbus_connection_flush(self.conn);
                dbus_connection_unref(self.conn);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveOp {
    None,
    Enroll,
    Verify,
}

pub struct DeviceClaimGuard<'a> {
    client: &'a FprintClient,
    dev_path: String,
    claimed: bool,
    active_op: ActiveOp,
    match_rules: Vec<String>,
}

impl<'a> DeviceClaimGuard<'a> {
    pub fn delete_enrolled_fingers_all(&self) -> Result<(), FprintError> {
        match self.client.call(
            &self.dev_path,
            FPRINT_DEVICE_IFACE,
            "DeleteEnrolledFingers2",
            &[],
        ) {
            Ok(_) | Err(FprintError::NoEnrolledPrints(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub fn delete_enrolled_finger(&self, finger: &str) -> Result<(), FprintError> {
        match self.client.call(
            &self.dev_path,
            FPRINT_DEVICE_IFACE,
            "DeleteEnrolledFinger",
            &[finger],
        ) {
            Ok(_) | Err(FprintError::NoEnrolledPrints(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub fn enroll_start(&mut self, finger: &str) -> Result<(), FprintError> {
        self.client.call(
            &self.dev_path,
            FPRINT_DEVICE_IFACE,
            "EnrollStart",
            &[finger],
        )?;
        self.active_op = ActiveOp::Enroll;
        Ok(())
    }

    pub fn enroll_stop(&mut self) -> Result<(), FprintError> {
        if self.active_op == ActiveOp::Enroll {
            self.active_op = ActiveOp::None;
            let _ = self.client.call_with_timeout(
                &self.dev_path,
                FPRINT_DEVICE_IFACE,
                "EnrollStop",
                &[],
                5_000,
            );
        }
        Ok(())
    }

    pub fn verify_start(&mut self, finger: &str) -> Result<(), FprintError> {
        self.client.call(
            &self.dev_path,
            FPRINT_DEVICE_IFACE,
            "VerifyStart",
            &[finger],
        )?;
        self.active_op = ActiveOp::Verify;
        Ok(())
    }

    pub fn verify_stop(&mut self) -> Result<(), FprintError> {
        if self.active_op == ActiveOp::Verify {
            self.active_op = ActiveOp::None;
            let _ = self.client.call_with_timeout(
                &self.dev_path,
                FPRINT_DEVICE_IFACE,
                "VerifyStop",
                &[],
                5_000,
            );
        }
        Ok(())
    }

    pub fn unix_fd(&self) -> Option<c_int> {
        let mut fd: c_int = -1;
        let ok = unsafe { dbus_connection_get_unix_fd(self.client.conn, &mut fd) };
        if ok != 0 && fd >= 0 {
            Some(fd)
        } else {
            None
        }
    }

    pub fn pop_events(&self) -> Vec<FprintEvent> {
        let mut events = Vec::new();
        unsafe { dbus_connection_read_write(self.client.conn, 0) };

        loop {
            let raw_msg = unsafe { dbus_connection_pop_message(self.client.conn) };
            if raw_msg.is_null() {
                break;
            }
            let msg = Msg(raw_msg);
            if unsafe { dbus_message_get_type(msg.0) } != DBUS_MESSAGE_TYPE_SIGNAL {
                continue;
            }
            if let Ok(c_path) = to_cstring(&self.dev_path) {
                if unsafe { dbus_message_has_path(msg.0, c_path.as_ptr()) } == 0 {
                    continue;
                }
            }

            if is_signal(msg.0, FPRINT_DEVICE_IFACE, "EnrollStatus") {
                if let Some((result, done)) = read_status_signal(msg.0) {
                    events.push(FprintEvent::EnrollStatus { result, done });
                }
            } else if is_signal(msg.0, FPRINT_DEVICE_IFACE, "VerifyStatus") {
                if let Some((result, done)) = read_status_signal(msg.0) {
                    events.push(FprintEvent::VerifyStatus { result, done });
                }
            } else if is_signal(msg.0, FPRINT_DEVICE_IFACE, "VerifyFingerSelected") {
                if let Some(finger) = read_single_string_signal(msg.0) {
                    events.push(FprintEvent::VerifyFingerSelected(finger));
                }
            } else if is_signal(msg.0, DBUS_PROPS_IFACE, "PropertiesChanged") {
                if let Some(ev) = read_properties_changed(msg.0) {
                    events.push(ev);
                }
            }
        }

        if unsafe { dbus_connection_get_is_connected(self.client.conn) } == 0 {
            events.push(FprintEvent::Disconnected);
        }
        events
    }

    pub fn release(&mut self) {
        let _ = self.enroll_stop();
        let _ = self.verify_stop();

        if self.claimed {
            self.claimed = false;
            let _ = self.client.call_with_timeout(
                &self.dev_path,
                FPRINT_DEVICE_IFACE,
                "Release",
                &[],
                5_000,
            );
        }

        for rule in self.match_rules.drain(..) {
            if let Ok(c_rule) = to_cstring(&rule) {
                let mut err = DbusErr::new();
                unsafe { dbus_bus_remove_match(self.client.conn, c_rule.as_ptr(), &mut err.0) };
            }
        }
        unsafe { dbus_connection_flush(self.client.conn) };
    }
}

impl Drop for DeviceClaimGuard<'_> {
    fn drop(&mut self) {
        self.release();
    }
}

fn is_signal(msg: *mut DBusMessage, iface: &str, member: &str) -> bool {
    let Ok(ci) = to_cstring(iface) else {
        return false;
    };
    let Ok(cm) = to_cstring(member) else {
        return false;
    };
    unsafe { dbus_message_is_signal(msg, ci.as_ptr(), cm.as_ptr()) != 0 }
}

fn read_status_signal(msg: *mut DBusMessage) -> Option<(String, bool)> {
    let mut iter = DBusMessageIter::default();
    if unsafe { dbus_message_iter_init(msg, &mut iter) } == 0 {
        return None;
    }
    if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_STRING {
        return None;
    }
    let mut s_ptr: *const c_char = std::ptr::null();
    unsafe { dbus_message_iter_get_basic(&mut iter, &mut s_ptr as *mut _ as *mut c_void) };
    let result = ptr_to_string(s_ptr);

    if unsafe { dbus_message_iter_next(&mut iter) } == 0 {
        return None;
    }
    if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_BOOLEAN {
        return None;
    }
    let mut done: dbus_bool_t = 0;
    unsafe { dbus_message_iter_get_basic(&mut iter, &mut done as *mut dbus_bool_t as *mut c_void) };
    Some((result, done != 0))
}

fn read_single_string_signal(msg: *mut DBusMessage) -> Option<String> {
    let mut iter = DBusMessageIter::default();
    if unsafe { dbus_message_iter_init(msg, &mut iter) } == 0 {
        return None;
    }
    if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_STRING {
        return None;
    }
    let mut s_ptr: *const c_char = std::ptr::null();
    unsafe { dbus_message_iter_get_basic(&mut iter, &mut s_ptr as *mut _ as *mut c_void) };
    Some(ptr_to_string(s_ptr))
}

fn read_properties_changed(msg: *mut DBusMessage) -> Option<FprintEvent> {
    let mut iter = DBusMessageIter::default();
    if unsafe { dbus_message_iter_init(msg, &mut iter) } == 0 {
        return None;
    }
    if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_STRING {
        return None;
    }
    let mut iface_ptr: *const c_char = std::ptr::null();
    unsafe { dbus_message_iter_get_basic(&mut iter, &mut iface_ptr as *mut _ as *mut c_void) };
    if ptr_to_string(iface_ptr) != FPRINT_DEVICE_IFACE {
        return None;
    }

    if unsafe { dbus_message_iter_next(&mut iter) } == 0 {
        return None;
    }
    if unsafe { dbus_message_iter_get_arg_type(&mut iter) } != DBUS_TYPE_ARRAY
        || unsafe { dbus_message_iter_get_element_type(&mut iter) } != DBUS_TYPE_DICT_ENTRY
    {
        return None;
    }

    let mut arr = DBusMessageIter::default();
    unsafe { dbus_message_iter_recurse(&mut iter, &mut arr) };

    let mut finger_present = None;
    let mut finger_needed = None;
    let mut num_enroll_stages = None;

    while unsafe { dbus_message_iter_get_arg_type(&mut arr) } == DBUS_TYPE_DICT_ENTRY {
        let mut entry = DBusMessageIter::default();
        unsafe { dbus_message_iter_recurse(&mut arr, &mut entry) };
        if unsafe { dbus_message_iter_get_arg_type(&mut entry) } == DBUS_TYPE_STRING {
            let mut key_ptr: *const c_char = std::ptr::null();
            unsafe {
                dbus_message_iter_get_basic(&mut entry, &mut key_ptr as *mut _ as *mut c_void)
            };
            let key = ptr_to_string(key_ptr);
            if unsafe { dbus_message_iter_next(&mut entry) } != 0
                && unsafe { dbus_message_iter_get_arg_type(&mut entry) } == DBUS_TYPE_VARIANT
            {
                let mut var = DBusMessageIter::default();
                unsafe { dbus_message_iter_recurse(&mut entry, &mut var) };
                let vtype = unsafe { dbus_message_iter_get_arg_type(&mut var) };
                match key.as_str() {
                    "finger-present" if vtype == DBUS_TYPE_BOOLEAN => {
                        let mut b: dbus_bool_t = 0;
                        unsafe {
                            dbus_message_iter_get_basic(&mut var, &mut b as *mut _ as *mut c_void)
                        };
                        finger_present = Some(b != 0);
                    }
                    "finger-needed" if vtype == DBUS_TYPE_BOOLEAN => {
                        let mut b: dbus_bool_t = 0;
                        unsafe {
                            dbus_message_iter_get_basic(&mut var, &mut b as *mut _ as *mut c_void)
                        };
                        finger_needed = Some(b != 0);
                    }
                    "num-enroll-stages" if vtype == DBUS_TYPE_INT32 => {
                        let mut n: i32 = 0;
                        unsafe {
                            dbus_message_iter_get_basic(&mut var, &mut n as *mut _ as *mut c_void)
                        };
                        if n > 0 {
                            num_enroll_stages = Some(n);
                        }
                    }
                    _ => {}
                }
            }
        }
        if unsafe { dbus_message_iter_get_arg_type(&mut arr) } == DBUS_TYPE_INVALID {
            break;
        }
        unsafe { dbus_message_iter_next(&mut arr) };
    }

    if finger_present.is_some() || finger_needed.is_some() || num_enroll_stages.is_some() {
        Some(FprintEvent::PropertiesChanged {
            finger_present,
            finger_needed,
            num_enroll_stages,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn verify_dbus_ffi_layouts() {
        assert_eq!(size_of::<DBusError>(), 32);
        assert_eq!(align_of::<DBusError>(), 8);
        assert_eq!(offset_of!(DBusError, name), 0);
        assert_eq!(offset_of!(DBusError, message), 8);

        assert_eq!(size_of::<DBusMessageIter>(), 72);
        assert_eq!(align_of::<DBusMessageIter>(), 8);
    }

    #[test]
    fn error_classification_maps_polkit_and_device_errors() {
        assert!(matches!(
            classify_dbus_error("net.reactivated.Fprint.Error.PermissionDenied", "denied"),
            FprintError::PermissionDenied(_)
        ));
        assert!(matches!(
            classify_dbus_error("net.reactivated.Fprint.Error.NoEnrolledPrints", "none"),
            FprintError::NoEnrolledPrints(_)
        ));
        assert!(matches!(
            classify_dbus_error("net.reactivated.Fprint.Error.NoSuchDevice", "missing"),
            FprintError::NoSuchDevice(_)
        ));
    }
}
