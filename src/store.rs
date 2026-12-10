//! OR-5 to OR-16. The append-only claim store,
//! mirroring the Python store of Rounds 1 and 2
//! phrase for phrase.
//!
//! The derive sites in the Python each run with
//! the interpreter stack of their own call chain,
//! and each was probed for its render budget (see
//! the digest module): claim_defects at read time
//! runs (990, 988) from check and due, which call
//! the loader directly, and (989, 987) from get,
//! subject and add, whose loads pass through the
//! store's soundness gate one frame deeper;
//! claim_defects inside add runs (993, 991), and
//! add's own derive_id (994, 992). A line's parse
//! has its own pair of caps, (9994 total, 9991 to
//! the deepest object), probed through the shipped
//! CLI and decided by the line scan below in the
//! parser's own order.

use std::collections::{HashMap, HashSet};
#[cfg(not(target_arch = "wasm32"))]
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

use crate::value::{Text, Value};

use crate::digest::{self, Budget};
use crate::emit::{self, Mode};
use crate::util::{self, Msg};

/// Render budget for `claim_defects` at read time when `check` and `due` call the loader directly.
pub const BUDGET_READ: Budget = (990, 988);
/// Render budget for `claim_defects` at read time when `get`, `subject` and `add` load through the soundness gate.
pub const BUDGET_READ_NARROW: Budget = (989, 987);
/// Render budget for `claim_defects` inside `add`.
pub const BUDGET_ADD_CHECK: Budget = (993, 991);
/// Render budget for the `derive_id` call that `add` makes for the new claim.
pub const BUDGET_ADD_DERIVE: Budget = (994, 992);
const LINE_DEPTH_CAP: usize = 9994;
const LINE_OBJECT_DEPTH_CAP: usize = 9991;

const REQUIRED: [&str; 6] = [
    "id",
    "text",
    "asserter",
    "asserted_at",
    "evidence",
    "supersedes",
];

/// A named refusal, or the crash class: the Python
/// dies with an uncaught exception and the port
/// answers with a silent exit 1 (named in the
/// dossier).
#[derive(Debug)]
pub enum StoreError {
    Named(Msg),
    Crash,
}

impl StoreError {
    /// A named refusal carrying `text` as its message.
    pub fn named(text: &str) -> StoreError {
        StoreError::Named(Msg::str(text))
    }

    /// The message as it is written to stderr. A crash renders as the empty string.
    pub fn text(&self) -> String {
        match self {
            StoreError::Named(msg) => msg.render_stderr(),
            StoreError::Crash => String::new(),
        }
    }

    /// Whether this is the crash class, which exits 1 without a message.
    pub fn is_crash(&self) -> bool {
        matches!(self, StoreError::Crash)
    }
}

fn named(message: Msg) -> StoreError {
    StoreError::Named(message)
}

fn msg_with(prefix: &str, text: &Text, suffix: &str) -> Msg {
    let mut out = Msg::str(prefix);
    out.push_text(text);
    out.push_str(suffix);
    out
}

/// An OS error the way the Python's main renders a
/// raw OSError: "[Errno N] strerror: 'path'", the
/// path the failing call carried, repr quoted.
#[cfg(not(target_arch = "wasm32"))]
fn os_error_with_path(errno: i32, error: &std::io::Error, display: &Msg) -> Msg {
    let mut message = Msg::str(&format!("[Errno {errno}] {}", util::strerror_text(error)));
    message.push_str(": ");
    let text = Text::from_units(display.0.clone());
    message.push_str(&crate::pyrepr::repr_text(&text));
    message
}

/// The record's path: the OS spelling the syscalls
/// take, and the display spelling the phrases print
/// (the Python's pathlib rendering of the argument).
#[derive(Clone)]
pub struct RecPath {
    pub os: PathBuf,
    pub display: Msg,
}

impl RecPath {
    /// Build a record path from UTF-16 code units, normalizing the display spelling and deriving the OS path from it.
    pub fn from_units(units: &[u16]) -> RecPath {
        let normalized = util::normalize_path_display(units);
        RecPath {
            os: util::os_path_from_units(&normalized),
            display: Msg(normalized),
        }
    }

    /// Build a record path from a string, decoded the way a command line argument is decoded.
    pub fn new(text: &str) -> RecPath {
        RecPath::from_units(&util::fsdecode_units(text.as_bytes()))
    }
}

/// The value stored under the key `name` when `value` is an object, or `None` when it is not an object or has no such key.
pub fn field<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    if let Value::Object(entries) = value {
        entries
            .iter()
            .find(|(key, _)| text_is(key, name))
            .map(|(_, item)| item)
    } else {
        None
    }
}

/// Whether `text` holds exactly the UTF-16 code units of `name`.
pub fn text_is(text: &Text, name: &str) -> bool {
    text.units() == Text::from_str(name).units()
}

fn as_text(value: &Value) -> Option<&Text> {
    if let Value::Str(text) = value {
        Some(text)
    } else {
        None
    }
}

fn non_empty_text(value: &Value) -> bool {
    matches!(value, Value::Str(text) if !text.units().is_empty())
}

/// The id of a claim without its id, together with
/// its position (OR-6a), under the budget of the
/// calling site.
pub fn derive_id(
    claim: &Value,
    position: usize,
    budget: Budget,
) -> Result<String, digest::DigestError> {
    let payload = Value::Object(vec![
        (Text::from_str("claim"), claim.clone()),
        (Text::from_str("position"), Value::Int(position.to_string())),
    ]);
    let hex = digest::digest_of(&payload, budget)?;
    Ok(format!("claim-{}", &hex[..16]))
}

fn is_iso_timestamp(value: &Value) -> bool {
    match as_text(value) {
        Some(text) => match text.as_str() {
            Some(plain) => crate::timeparse::parse_timestamp(&plain).is_some(),
            None => false,
        },
        None => false,
    }
}

/// OR-13a: exactly YYYY-MM-DD and a real calendar
/// day. The Python's digit test accepts every
/// Unicode decimal digit, but its calendar parse
/// then refuses the non-ASCII ones (probed), so the
/// net form is ASCII digits only.
pub fn is_iso_date_text(text: &Text) -> bool {
    let units = text.units();
    if units.len() != 10 {
        return false;
    }
    let digit = |unit: u16| -> Option<u32> {
        if (b'0' as u16..=b'9' as u16).contains(&unit) {
            Some((unit - b'0' as u16) as u32)
        } else {
            None
        }
    };
    if units[4] != b'-' as u16 || units[7] != b'-' as u16 {
        return false;
    }
    let mut digits = [0u32; 8];
    for (slot, index) in [0usize, 1, 2, 3, 5, 6, 8, 9].iter().enumerate() {
        match digit(units[*index]) {
            Some(d) => digits[slot] = d,
            None => return false,
        }
    }
    let year = digits[0] * 1000 + digits[1] * 100 + digits[2] * 10 + digits[3];
    let month = digits[4] * 10 + digits[5];
    let day = digits[6] * 10 + digits[7];
    if year == 0 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    (1..=days[(month - 1) as usize]).contains(&day)
}

fn is_iso_date(value: &Value) -> bool {
    match as_text(value) {
        Some(text) => is_iso_date_text(text),
        None => false,
    }
}

/// Shape defects of one parsed line (OR-5, OR-5a,
/// OR-11a). Every defect is named; one bad field
/// never hides another.
pub fn claim_defects(claim: &Value, line_no: usize, position: usize, budget: Budget) -> Vec<Msg> {
    let where_ = format!("line {line_no}");
    let mut defects: Vec<Msg> = Vec::new();
    if !matches!(claim, Value::Object(_)) {
        return vec![Msg::str(&format!("{where_}: not a claim object"))];
    }
    for name in REQUIRED {
        if field(claim, name).is_none() {
            defects.push(Msg::str(&format!("{where_}: missing field {name}")));
        }
    }
    if let Some(id) = field(claim, "id") {
        if !non_empty_text(id) {
            defects.push(Msg::str(&format!(
                "{where_}: id must be a non-empty string"
            )));
        }
    }
    if let Some(text) = field(claim, "text") {
        if !non_empty_text(text) {
            defects.push(Msg::str(&format!(
                "{where_}: text must be a non-empty string"
            )));
        }
    }
    if let Some(asserter) = field(claim, "asserter") {
        if !non_empty_text(asserter) {
            defects.push(Msg::str(&format!(
                "{where_}: asserter must be a non-empty string"
            )));
        }
    }
    if let Some(asserted_at) = field(claim, "asserted_at") {
        if !is_iso_timestamp(asserted_at) {
            defects.push(Msg::str(&format!(
                "{where_}: asserted_at is not an ISO timestamp"
            )));
        }
    }
    if let Some(evidence) = field(claim, "evidence") {
        match evidence {
            Value::Array(items) => {
                if items.is_empty() {
                    defects.push(Msg::str(&format!(
                        "{where_}: evidence must hold at least one entry"
                    )));
                } else {
                    for (index, entry) in items.iter().enumerate() {
                        let sound = matches!(entry, Value::Object(_))
                            && field(entry, "source").map(non_empty_text).unwrap_or(false)
                            && field(entry, "reference")
                                .map(non_empty_text)
                                .unwrap_or(false);
                        if !sound {
                            defects.push(Msg::str(&format!(
                                "{where_}: evidence[{index}] must name a source and a reference"
                            )));
                        }
                    }
                }
            }
            _ => defects.push(Msg::str(&format!("{where_}: evidence must be a list"))),
        }
    }
    if let Some(supersedes) = field(claim, "supersedes") {
        if !matches!(supersedes, Value::Null) && as_text(supersedes).is_none() {
            defects.push(Msg::str(&format!(
                "{where_}: supersedes must be an id or null"
            )));
        }
    }
    if let Some(subject) = field(claim, "subject") {
        if !matches!(subject, Value::Null) && as_text(subject).is_none() {
            defects.push(Msg::str(&format!("{where_}: subject must be a string")));
        }
    }
    if let Some(due) = field(claim, "due") {
        if !matches!(due, Value::Null) && !is_iso_date(due) {
            defects.push(Msg::str(&format!("{where_}: due is not an ISO date")));
        }
    }
    if REQUIRED.iter().all(|name| field(claim, name).is_some())
        && matches!(field(claim, "id"), Some(Value::Str(_)))
    {
        let without = Value::Object(match claim {
            Value::Object(entries) => entries
                .iter()
                .filter(|(key, _)| !text_is(key, "id"))
                .cloned()
                .collect(),
            _ => Vec::new(),
        });
        match derive_id(&without, position, budget) {
            Err(_) => defects.push(Msg::str(&format!(
                "{where_}: the claim cannot be rendered under canonical form 1, \
                 so its id cannot be verified"
            ))),
            Ok(expected) => {
                if let Some(Value::Str(id)) = field(claim, "id") {
                    if id.as_str().as_deref() != Some(expected.as_str()) {
                        defects.push(Msg::str(&format!(
                            "{where_}: id does not match its derivation"
                        )));
                    }
                }
            }
        }
    }
    defects
}

/// How a record line's parse ends, decided in the
/// order the Python's parser meets its own endings.
/// The interpreter runs one recursive descent: the
/// object pairs hook raises a repeated key as the
/// object holding it closes, a lexical or structural
/// error ends the parse where it stands, and the
/// recursion limit ends it where the nesting passes
/// the caps. One strict iterative scan over the line
/// decides all three in that order: tokens are
/// validated as the Python's scanner validates them
/// (strict escapes, strict numbers, the literal
/// words and the NaN and Infinity constants this
/// loader accepts, no raw control characters in
/// strings), so a duplicate is named only when the
/// hook would have fired before any error, and the
/// depth refusal is measured on the value the parser
/// actually reads, never on trailing text it never
/// reaches. A clean scan hands the line to the crate
/// reader for the value itself.
enum LineScan {
    Clean,
    Duplicate(Text),
    NotJson,
    TooDeep,
}

struct ScanFrame {
    object: bool,
    seen: Vec<Text>,
    pending: Option<Text>,
}

#[derive(Clone, Copy, PartialEq)]
enum ScanState {
    Value,
    ValueOrArrayEnd,
    KeyOrEnd,
    Key,
    Colon,
    Sep,
    TopEnd,
}

fn scan_done(stack: &[ScanFrame]) -> ScanState {
    if stack.is_empty() {
        ScanState::TopEnd
    } else {
        ScanState::Sep
    }
}

fn scan_ws(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && matches!(chars[*pos], ' ' | '\t' | '\n' | '\r') {
        *pos += 1;
    }
}

/// Scan a string strictly. With decode, the string's
/// text comes back (the object key case); without,
/// only its validity. A bad escape, a raw control
/// character, or an unterminated string is invalid.
fn scan_string(chars: &[char], pos: &mut usize, decode: bool) -> Option<Option<Text>> {
    // chars[*pos] is the opening quote.
    *pos += 1;
    let mut units: Vec<u16> = Vec::new();
    while *pos < chars.len() {
        let ch = chars[*pos];
        match ch {
            '"' => {
                *pos += 1;
                return Some(if decode {
                    Some(Text::from_units(units))
                } else {
                    None
                });
            }
            '\\' => {
                *pos += 1;
                if *pos >= chars.len() {
                    return None;
                }
                let esc = chars[*pos];
                *pos += 1;
                let unit = match esc {
                    '"' => '"' as u16,
                    '\\' => '\\' as u16,
                    '/' => '/' as u16,
                    'b' => 8,
                    'f' => 12,
                    'n' => '\n' as u16,
                    'r' => '\r' as u16,
                    't' => '\t' as u16,
                    'u' => {
                        let mut value: u32 = 0;
                        for _ in 0..4 {
                            if *pos >= chars.len() {
                                return None;
                            }
                            value = value * 16 + chars[*pos].to_digit(16)?;
                            *pos += 1;
                        }
                        value as u16
                    }
                    _ => return None,
                };
                if decode {
                    units.push(unit);
                }
            }
            _ => {
                if (ch as u32) < 0x20 {
                    return None;
                }
                if decode {
                    let mut buf = [0u16; 2];
                    units.extend_from_slice(ch.encode_utf16(&mut buf));
                }
                *pos += 1;
            }
        }
    }
    None
}

/// Scan a number in the Python's strict grammar: an
/// optional minus, an integer part with no leading
/// zeros, and optional fraction and exponent parts
/// that each demand at least one digit.
fn scan_number(chars: &[char], pos: &mut usize) -> bool {
    let mut at = *pos;
    if at < chars.len() && chars[at] == '-' {
        at += 1;
    }
    if at >= chars.len() {
        return false;
    }
    if chars[at] == '0' {
        at += 1;
    } else if chars[at].is_ascii_digit() {
        while at < chars.len() && chars[at].is_ascii_digit() {
            at += 1;
        }
    } else {
        return false;
    }
    if at < chars.len() && chars[at] == '.' {
        at += 1;
        if at >= chars.len() || !chars[at].is_ascii_digit() {
            return false;
        }
        while at < chars.len() && chars[at].is_ascii_digit() {
            at += 1;
        }
    }
    if at < chars.len() && (chars[at] == 'e' || chars[at] == 'E') {
        at += 1;
        if at < chars.len() && (chars[at] == '+' || chars[at] == '-') {
            at += 1;
        }
        if at >= chars.len() || !chars[at].is_ascii_digit() {
            return false;
        }
        while at < chars.len() && chars[at].is_ascii_digit() {
            at += 1;
        }
    }
    *pos = at;
    true
}

/// Scan a scalar: a literal word, one of the
/// constants the loader accepts (NaN and the two
/// Infinities; a negated NaN is not among them,
/// probed), or a strict number.
fn scan_scalar(chars: &[char], pos: &mut usize) -> bool {
    fn word(chars: &[char], pos: &mut usize, text: &str) -> bool {
        let want: Vec<char> = text.chars().collect();
        let rest = &chars[*pos..];
        if rest.len() >= want.len() && rest[..want.len()] == want[..] {
            *pos += want.len();
            true
        } else {
            false
        }
    }
    match chars[*pos] {
        't' => word(chars, pos, "true"),
        'f' => word(chars, pos, "false"),
        'n' => word(chars, pos, "null"),
        'N' => word(chars, pos, "NaN"),
        'I' => word(chars, pos, "Infinity"),
        '-' => {
            if chars.get(*pos + 1) == Some(&'I') {
                word(chars, pos, "-Infinity")
            } else {
                scan_number(chars, pos)
            }
        }
        '0'..='9' => scan_number(chars, pos),
        _ => false,
    }
}

fn scan_line(line: &str) -> LineScan {
    let chars: Vec<char> = line.chars().collect();
    let mut pos = 0usize;
    let mut stack: Vec<ScanFrame> = Vec::new();
    let mut objects = 0usize;
    let mut state = ScanState::Value;
    loop {
        match state {
            ScanState::TopEnd => {
                scan_ws(&chars, &mut pos);
                return if pos == chars.len() {
                    LineScan::Clean
                } else {
                    LineScan::NotJson
                };
            }
            ScanState::Value | ScanState::ValueOrArrayEnd => {
                scan_ws(&chars, &mut pos);
                if pos >= chars.len() {
                    return LineScan::NotJson;
                }
                let ch = chars[pos];
                if ch == ']' && state == ScanState::ValueOrArrayEnd {
                    pos += 1;
                    stack.pop();
                    state = scan_done(&stack);
                    continue;
                }
                match ch {
                    '{' | '[' => {
                        let object = ch == '{';
                        if stack.len() + 1 > LINE_DEPTH_CAP
                            || (object && objects + 1 > LINE_OBJECT_DEPTH_CAP)
                        {
                            return LineScan::TooDeep;
                        }
                        if object {
                            objects += 1;
                        }
                        stack.push(ScanFrame {
                            object,
                            seen: Vec::new(),
                            pending: None,
                        });
                        pos += 1;
                        state = if object {
                            ScanState::KeyOrEnd
                        } else {
                            ScanState::ValueOrArrayEnd
                        };
                    }
                    '"' => {
                        if scan_string(&chars, &mut pos, false).is_none() {
                            return LineScan::NotJson;
                        }
                        state = scan_done(&stack);
                    }
                    _ => {
                        if !scan_scalar(&chars, &mut pos) {
                            return LineScan::NotJson;
                        }
                        state = scan_done(&stack);
                    }
                }
            }
            ScanState::KeyOrEnd | ScanState::Key => {
                scan_ws(&chars, &mut pos);
                if pos >= chars.len() {
                    return LineScan::NotJson;
                }
                if chars[pos] == '}' && state == ScanState::KeyOrEnd {
                    pos += 1;
                    let frame = stack.pop().expect("an open object");
                    objects -= 1;
                    if let Some(key) = frame.pending {
                        return LineScan::Duplicate(key);
                    }
                    state = scan_done(&stack);
                    continue;
                }
                if chars[pos] != '"' {
                    return LineScan::NotJson;
                }
                let key = match scan_string(&chars, &mut pos, true) {
                    Some(Some(key)) => key,
                    _ => return LineScan::NotJson,
                };
                let frame = stack.last_mut().expect("an open object");
                if frame.seen.iter().any(|held| held.units() == key.units()) {
                    if frame.pending.is_none() {
                        frame.pending = Some(key);
                    }
                } else {
                    frame.seen.push(key);
                }
                state = ScanState::Colon;
            }
            ScanState::Colon => {
                scan_ws(&chars, &mut pos);
                if pos < chars.len() && chars[pos] == ':' {
                    pos += 1;
                    state = ScanState::Value;
                } else {
                    return LineScan::NotJson;
                }
            }
            ScanState::Sep => {
                scan_ws(&chars, &mut pos);
                if pos >= chars.len() {
                    return LineScan::NotJson;
                }
                let top_object = stack.last().map(|frame| frame.object).unwrap_or(false);
                match chars[pos] {
                    ',' => {
                        pos += 1;
                        state = if top_object {
                            ScanState::Key
                        } else {
                            ScanState::Value
                        };
                    }
                    '}' if top_object => {
                        pos += 1;
                        let frame = stack.pop().expect("an open object");
                        objects -= 1;
                        if let Some(key) = frame.pending {
                            return LineScan::Duplicate(key);
                        }
                        state = scan_done(&stack);
                    }
                    ']' if !top_object => {
                        pos += 1;
                        stack.pop();
                        state = scan_done(&stack);
                    }
                    _ => return LineScan::NotJson,
                }
            }
        }
    }
}

/// The claims superseding one target, in record
/// order: (line number, the superseding claim's id,
/// held as the value it is; the fork phrase renders
/// it the way the Python's f-string renders
/// claim.get("id")).
type ForkSources = Vec<(usize, Value)>;

/// A fork source's id in the phrase: a string names
/// itself, a missing id is None, and anything else
/// renders as its repr.
fn fork_source(id: &Value) -> Msg {
    match id {
        Value::Str(text) => Msg(text.units().to_vec()),
        Value::Null => Msg::str("None"),
        other => Msg::str(&crate::pyrepr::repr_value(other)),
    }
}

fn is_blank_line(line: &str) -> bool {
    line.chars()
        .all(|ch| ch.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&ch))
}

/// Audit raw JSONL bytes (UTF-8 with optional BOM) and return `(claims, defects)`
/// with 1-based line numbers attached.
pub fn load_record_bytes(raw: &[u8], budget: Budget) -> (Vec<Value>, Vec<Msg>) {
    if raw.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let body = if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &raw[3..]
    } else {
        raw
    };
    let text = match String::from_utf8(body.to_vec()) {
        Ok(text) => text,
        Err(_) => return (Vec::new(), vec![Msg::str("the record is not valid UTF-8")]),
    };
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let mut defects: Vec<Msg> = Vec::new();
    let mut parsed: Vec<Option<(usize, Value)>> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let line_no = index + 1;
        if is_blank_line(line) {
            defects.push(Msg::str(&format!("line {line_no}: blank line")));
            parsed.push(None);
            continue;
        }
        match scan_line(line) {
            LineScan::TooDeep => {
                defects.push(Msg::str(&format!(
                    "line {line_no}: nesting too deep to read"
                )));
                parsed.push(None);
            }
            LineScan::Duplicate(key) => {
                defects.push(msg_with(
                    &format!("line {line_no}: duplicate key "),
                    &key,
                    "",
                ));
                parsed.push(None);
            }
            LineScan::NotJson => {
                defects.push(Msg::str(&format!("line {line_no}: not JSON")));
                parsed.push(None);
            }
            LineScan::Clean => match crate::json::parse(line) {
                Ok(claim) => {
                    defects.extend(claim_defects(&claim, line_no, index, budget));
                    parsed.push(Some((line_no, claim)));
                }
                Err(_) => {
                    defects.push(Msg::str(&format!("line {line_no}: not JSON")));
                    parsed.push(None);
                }
            },
        }
    }
    let numbered: Vec<(usize, &Value)> = parsed
        .iter()
        .filter_map(|entry| entry.as_ref())
        .filter(|(_, claim)| matches!(claim, Value::Object(_)))
        .map(|(line_no, claim)| (*line_no, claim))
        .collect();
    let claims: Vec<Value> = numbered.iter().map(|(_, claim)| (*claim).clone()).collect();
    let mut line_of: HashMap<Vec<u16>, usize> = HashMap::with_capacity(numbered.len());
    for (line_no, claim) in &numbered {
        if let Some(Value::Str(cid)) = field(claim, "id") {
            if line_of.contains_key(cid.units()) {
                defects.push(msg_with(
                    &format!("line {line_no}: id "),
                    cid,
                    " appears twice",
                ));
            }
            line_of.insert(cid.units().to_vec(), *line_no);
        }
    }
    let mut superseded_by: Vec<(Text, ForkSources)> = Vec::new();
    let mut superseded_index: HashMap<Vec<u16>, usize> = HashMap::new();
    for (line_no, claim) in &numbered {
        if let Some(Value::Str(target)) = field(claim, "supersedes") {
            if !line_of.contains_key(target.units()) {
                defects.push(msg_with(
                    &format!("line {line_no}: supersedes names no claim in the record, "),
                    target,
                    "",
                ));
            }
            let source = (*line_no, field(claim, "id").cloned().unwrap_or(Value::Null));
            if let Some(&slot) = superseded_index.get(target.units()) {
                superseded_by[slot].1.push(source);
            } else {
                let slot = superseded_by.len();
                superseded_index.insert(target.units().to_vec(), slot);
                superseded_by.push((target.clone(), vec![source]));
            }
        }
    }
    for (target, sources) in &superseded_by {
        if sources.len() > 1 {
            let target_line = line_of
                .get(target.units())
                .map(|n| n.to_string())
                .unwrap_or_else(|| "?".to_string());
            let mut message = Msg::str(&format!("line {}: claim ", sources[1].0));
            message.push_text(target);
            message.push_str(&format!(
                " (line {target_line}) is superseded by two claims, "
            ));
            message.push_msg(&fork_source(&sources[0].1));
            message.push_str(" and ");
            message.push_msg(&fork_source(&sources[1].1));
            message.push_str(", a fork");
            defects.push(message);
        }
    }
    (claims, defects)
}

/// Return (claims, defects): every claim in order
/// and every defect in the record, line numbers
/// attached. The budget is the calling entry's:
/// check and due load directly under BUDGET_READ,
/// the store's gated loads run one frame deeper
/// under BUDGET_READ_NARROW.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_record(path: &RecPath, budget: Budget) -> (Vec<Value>, Vec<Msg>) {
    let raw = match std::fs::read(&path.os) {
        Ok(raw) => raw,
        Err(_) => {
            let mut message = Msg::str("cannot read the record, ");
            message.push_msg(&path.display);
            return (Vec::new(), vec![message]);
        }
    };
    load_record_bytes(&raw, budget)
}

fn require_sound(defects: &[Msg]) -> Result<(), StoreError> {
    if defects.is_empty() {
        Ok(())
    } else {
        let mut message = Msg::str("the record has defects: ");
        message.push_msg(&util::join_msgs(defects, "; "));
        Err(named(message))
    }
}

/// OR-8b: the subjects a live head answers for: its
/// own subject, or every subject along its chain
/// when it carries none.
fn answers(claim: &Value, chain: &[Value]) -> Vec<Text> {
    if let Some(Value::Str(own)) = field(claim, "subject") {
        return vec![own.clone()];
    }
    let mut out: Vec<Text> = Vec::new();
    for link in chain {
        if let Some(Value::Str(subject)) = field(link, "subject") {
            if !out.iter().any(|held| held.units() == subject.units()) {
                out.push(subject.clone());
            }
        }
    }
    out
}

fn index_by_id(claims: &[Value]) -> HashMap<&[u16], &Value> {
    let mut by_id: HashMap<&[u16], &Value> = HashMap::with_capacity(claims.len());
    for item in claims {
        if let Some(Value::Str(cid)) = field(item, "id") {
            by_id.insert(cid.units(), item);
        }
    }
    by_id
}

fn build_chain_indexed<'a>(
    by_id: &HashMap<&[u16], &'a Value>,
    claim: &'a Value,
) -> Result<Vec<Value>, StoreError> {
    let mut chain = vec![claim.clone()];
    let mut seen: HashSet<&[u16]> = HashSet::new();
    if let Some(Value::Str(cid)) = field(claim, "id") {
        seen.insert(cid.units());
    }
    let mut current = claim;
    while let Some(Value::Str(target)) = field(current, "supersedes") {
        let parent = by_id
            .get(target.units())
            .copied()
            .ok_or(StoreError::Crash)?;
        if let Some(Value::Str(pid)) = field(parent, "id") {
            if !seen.insert(pid.units()) {
                break;
            }
        }
        chain.push(parent.clone());
        current = parent;
    }
    chain.reverse();
    Ok(chain)
}

fn retrieval(claim: &Value, chain: Vec<Value>) -> Value {
    Value::Object(vec![
        (Text::from_str("claim"), claim.clone()),
        (Text::from_str("chain"), Value::Array(chain)),
    ])
}

fn superseded_set(claims: &[Value]) -> HashSet<&[u16]> {
    let mut set = HashSet::with_capacity(claims.len());
    for claim in claims {
        if let Some(Value::Str(target)) = field(claim, "supersedes") {
            set.insert(target.units());
        }
    }
    set
}

fn is_superseded(set: &HashSet<&[u16]>, claim: &Value) -> bool {
    match field(claim, "id") {
        Some(Value::Str(id)) => set.contains(id.units()),
        _ => false,
    }
}

// ---------- OR-L2: Multi-agent advisory exclusive locking ----------

#[cfg(not(target_arch = "wasm32"))]
struct OsFileLock {
    file: std::fs::File,
}

#[cfg(all(unix, not(target_arch = "wasm32")))]
extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}

#[cfg(all(unix, not(target_arch = "wasm32")))]
fn lock_file_exclusive(file: &std::fs::File) -> std::io::Result<()> {
    use std::os::unix::io::AsRawFd;
    const LOCK_EX: i32 = 2;
    loop {
        let rc = unsafe { flock(file.as_raw_fd(), LOCK_EX) };
        if rc == 0 {
            return Ok(());
        }
        let err = std::io::Error::last_os_error();
        if err.kind() != std::io::ErrorKind::Interrupted {
            return Err(err);
        }
    }
}

#[cfg(all(unix, not(target_arch = "wasm32")))]
impl Drop for OsFileLock {
    fn drop(&mut self) {
        use std::os::unix::io::AsRawFd;
        const LOCK_UN: i32 = 8;
        let _ = unsafe { flock(self.file.as_raw_fd(), LOCK_UN) };
    }
}

#[cfg(all(windows, not(target_arch = "wasm32")))]
#[repr(C)]
struct WinOverlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    h_event: *mut core::ffi::c_void,
}

#[cfg(all(windows, not(target_arch = "wasm32")))]
extern "system" {
    fn LockFileEx(
        h_file: *mut core::ffi::c_void,
        dw_flags: u32,
        dw_reserved: u32,
        n_number_of_bytes_to_lock_low: u32,
        n_number_of_bytes_to_lock_high: u32,
        lp_overlapped: *mut WinOverlapped,
    ) -> i32;
    fn UnlockFileEx(
        h_file: *mut core::ffi::c_void,
        dw_reserved: u32,
        n_number_of_bytes_to_unlock_low: u32,
        n_number_of_bytes_to_unlock_high: u32,
        lp_overlapped: *mut WinOverlapped,
    ) -> i32;
}

#[cfg(all(windows, not(target_arch = "wasm32")))]
fn lock_file_exclusive(file: &std::fs::File) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
    let mut overlapped = WinOverlapped {
        internal: 0,
        internal_high: 0,
        offset: 0,
        offset_high: 0,
        h_event: core::ptr::null_mut(),
    };
    let ok = unsafe {
        LockFileEx(
            file.as_raw_handle(),
            LOCKFILE_EXCLUSIVE_LOCK,
            0,
            1,
            0,
            &mut overlapped,
        )
    };
    if ok != 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(all(windows, not(target_arch = "wasm32")))]
impl Drop for OsFileLock {
    fn drop(&mut self) {
        use std::os::windows::io::AsRawHandle;
        let mut overlapped = WinOverlapped {
            internal: 0,
            internal_high: 0,
            offset: 0,
            offset_high: 0,
            h_event: core::ptr::null_mut(),
        };
        let _ = unsafe { UnlockFileEx(self.file.as_raw_handle(), 0, 1, 0, &mut overlapped) };
    }
}

#[cfg(not(any(unix, windows, target_arch = "wasm32")))]
fn lock_file_exclusive(_file: &std::fs::File) -> std::io::Result<()> {
    Ok(())
}

#[cfg(not(any(unix, windows, target_arch = "wasm32")))]
impl Drop for OsFileLock {
    fn drop(&mut self) {}
}

#[cfg(not(target_arch = "wasm32"))]
struct AddLockGuard {
    _record_lock: Option<OsFileLock>,
    _path_lock: OsFileLock,
    _thread_guard: std::sync::MutexGuard<'static, ()>,
}

#[cfg(not(target_arch = "wasm32"))]
fn canonicalize_parent_plus_name(path: &std::path::Path) -> std::path::PathBuf {
    if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        if let Ok(canon_parent) = std::fs::canonicalize(parent) {
            return canon_parent.join(name);
        }
    }
    path.to_path_buf()
}

#[cfg(not(target_arch = "wasm32"))]
fn canonical_lock_key(path: &std::path::Path) -> String {
    use sha2::Digest;
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let normalized = if let Ok(canon) = std::fs::canonicalize(&abs) {
        canon
    } else if let Ok(target) = std::fs::read_link(&abs) {
        let joined = if target.is_absolute() {
            target
        } else if let Some(parent) = abs.parent() {
            parent.join(target)
        } else {
            target
        };
        std::fs::canonicalize(&joined).unwrap_or_else(|_| canonicalize_parent_plus_name(&joined))
    } else {
        canonicalize_parent_plus_name(&abs)
    };
    let digest = sha2::Sha256::digest(normalized.as_os_str().as_encoded_bytes());
    digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn acquire_add_lock(path: &std::path::Path) -> Result<AddLockGuard, StoreError> {
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<HashMap<String, &'static Mutex<()>>>> = OnceLock::new();
    let key = canonical_lock_key(path);
    let mutex_ref: &'static Mutex<()> = {
        let mut map = TABLE
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        map.entry(key.clone())
            .or_insert_with(|| Box::leak(Box::new(Mutex::new(()))))
    };
    let thread_guard = mutex_ref.lock().unwrap_or_else(|e| e.into_inner());
    let lock_path = std::env::temp_dir().join(format!("onrecord-add-{key}.lock"));
    let lock_file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|err| StoreError::named(&format!("cannot lock the record, {err}")))?;
    lock_file_exclusive(&lock_file)
        .map_err(|err| StoreError::named(&format!("cannot lock the record, {err}")))?;
    let path_lock = OsFileLock { file: lock_file };
    #[cfg(unix)]
    let record_lock = match std::fs::OpenOptions::new().read(true).open(path) {
        Ok(file) => {
            lock_file_exclusive(&file)
                .map_err(|err| StoreError::named(&format!("cannot lock the record, {err}")))?;
            Some(OsFileLock { file })
        }
        Err(err)
            if err.kind() == std::io::ErrorKind::NotFound
                || err.raw_os_error() == Some(util::ENAMETOOLONG) =>
        {
            None
        }
        Err(_) => None,
    };
    #[cfg(not(unix))]
    let record_lock: Option<OsFileLock> = None;
    Ok(AddLockGuard {
        _record_lock: record_lock,
        _path_lock: path_lock,
        _thread_guard: thread_guard,
    })
}

/// A claim to append with [`Store::add`]. The store derives the claim id from these fields and the claim's position in the record.
///
/// `evidence` must hold at least one entry and `asserted_at` must be an ISO timestamp. `supersedes` names the claim this one replaces, which must not already be superseded. `subject` and `due` are optional, and `extra` carries any further properties a downstream tool adds.
pub struct AddClaim {
    pub text: Text,
    pub asserter: Text,
    pub asserted_at: Text,
    pub evidence: Value,
    pub supersedes: Option<Text>,
    pub subject: Option<Text>,
    pub due: Option<Text>,
    pub extra: Vec<(Text, Value)>,
}

fn build_claim_for_add(claims: &[Value], request: AddClaim) -> Result<(String, Value), StoreError> {
    if let Some(supersedes) = &request.supersedes {
        let by_id = index_by_id(claims);
        if !by_id.contains_key(supersedes.units()) {
            return Err(named(msg_with(
                "supersedes names no claim in the record, ",
                supersedes,
                "",
            )));
        }
        let superseded = superseded_set(claims);
        if superseded.contains(supersedes.units()) {
            return Err(named(msg_with(
                "claim ",
                supersedes,
                " has already been superseded",
            )));
        }
    }
    let mut entries: Vec<(Text, Value)> = vec![
        (Text::from_str("text"), Value::Str(request.text.clone())),
        (
            Text::from_str("asserter"),
            Value::Str(request.asserter.clone()),
        ),
        (
            Text::from_str("asserted_at"),
            Value::Str(request.asserted_at.clone()),
        ),
        (Text::from_str("evidence"), request.evidence.clone()),
        (
            Text::from_str("supersedes"),
            match &request.supersedes {
                Some(id) => Value::Str(id.clone()),
                None => Value::Null,
            },
        ),
    ];
    if let Some(subject) = &request.subject {
        entries.push((Text::from_str("subject"), Value::Str(subject.clone())));
    }
    if let Some(due) = &request.due {
        entries.push((Text::from_str("due"), Value::Str(due.clone())));
    }
    for (key, value) in &request.extra {
        if text_is(key, "id") || entries.iter().any(|(held, _)| held.units() == key.units()) {
            return Err(named(msg_with(
                "extra field ",
                key,
                " collides with a claim field",
            )));
        }
        entries.push((key.clone(), value.clone()));
    }
    let claim = Value::Object(entries);
    if let Some(dup) = first_duplicate_object_key(&claim) {
        return Err(named(msg_with("duplicate key ", dup, " in claim")));
    }
    // Position is the count of lines in the record;
    // a sound record holds one claim per line, so
    // the loaded claims are that count (the
    // invariant OR-6a stands on).
    let position = claims.len();
    let claim_id = derive_id(&claim, position, BUDGET_ADD_DERIVE)
        .map_err(|_| StoreError::named("the claim cannot be rendered under canonical form 1"))?;
    let mut stored_entries = vec![(Text::from_str("id"), Value::Str(Text::from_str(&claim_id)))];
    if let Value::Object(entries) = &claim {
        stored_entries.extend(entries.iter().cloned());
    }
    let stored = Value::Object(stored_entries);
    let defects = claim_defects(&stored, position + 1, position, BUDGET_ADD_CHECK);
    if let Some(first) = defects.into_iter().next() {
        return Err(StoreError::Named(strip_line_prefix(&first)));
    }
    Ok((claim_id, stored))
}

fn first_duplicate_object_key(value: &Value) -> Option<&Text> {
    match value {
        Value::Object(entries) => {
            let mut seen = HashSet::new();
            for (k, v) in entries {
                if !seen.insert(k.units()) {
                    return Some(k);
                }
                if let Some(dup) = first_duplicate_object_key(v) {
                    return Some(dup);
                }
            }
            None
        }
        Value::Array(items) => items.iter().find_map(first_duplicate_object_key),
        _ => None,
    }
}

fn get_from_claims(claims: &[Value], claim_id: &Text) -> Result<Value, StoreError> {
    let by_id = index_by_id(claims);
    let claim = by_id
        .get(claim_id.units())
        .copied()
        .ok_or_else(|| named(msg_with("no claim with id ", claim_id, "")))?;
    let chain = build_chain_indexed(&by_id, claim)?;
    Ok(retrieval(claim, chain))
}

fn subject_from_claims(claims: &[Value], key: &Text) -> Result<Value, StoreError> {
    let by_id = index_by_id(claims);
    let superseded = superseded_set(claims);
    let mut live: Vec<(&Value, Vec<Value>)> = Vec::new();
    for claim in claims {
        if is_superseded(&superseded, claim) {
            continue;
        }
        let chain = build_chain_indexed(&by_id, claim)?;
        if answers(claim, &chain)
            .iter()
            .any(|s| s.units() == key.units())
        {
            live.push((claim, chain));
        }
    }
    match live.len() {
        0 => Err(named(msg_with("no live claim on subject ", key, ""))),
        1 => {
            let (claim, chain) = live.into_iter().next().expect("one live claim");
            Ok(retrieval(claim, chain))
        }
        _ => Ok(Value::Object(vec![
            (Text::from_str("conflict"), Value::Bool(true)),
            (Text::from_str("subject"), Value::Str(key.clone())),
            (
                Text::from_str("claims"),
                Value::Array(
                    live.into_iter()
                        .map(|(claim, chain)| retrieval(claim, chain))
                        .collect(),
                ),
            ),
        ])),
    }
}

fn due_from_claims(claims: &[Value], as_of: &Text) -> Result<Value, StoreError> {
    let by_id = index_by_id(claims);
    let superseded = superseded_set(claims);
    let mut due: Vec<(&Text, usize, &Value)> = Vec::new();
    for (position, claim) in claims.iter().enumerate() {
        if is_superseded(&superseded, claim) {
            continue;
        }
        if let Some(Value::Str(due_date)) = field(claim, "due") {
            if due_date.units() <= as_of.units() {
                due.push((due_date, position, claim));
            }
        }
    }
    due.sort_by(|a, b| a.0.units().cmp(b.0.units()).then(a.1.cmp(&b.1)));
    let mut documents = Vec::with_capacity(due.len());
    for (_, _, claim) in &due {
        let chain = build_chain_indexed(&by_id, claim)?;
        documents.push(retrieval(claim, chain));
    }
    let mut counts: HashMap<Vec<u16>, (Text, usize)> = HashMap::new();
    for document in &documents {
        if let Some(claim) = field(document, "claim") {
            if let Some(Value::Array(chain)) = field(document, "chain") {
                for subject in answers(claim, chain) {
                    counts
                        .entry(subject.units().to_vec())
                        .and_modify(|(_, count)| *count += 1)
                        .or_insert((subject, 1));
                }
            }
        }
    }
    let mut conflicts: Vec<Text> = counts
        .into_values()
        .filter(|(_, count)| *count > 1)
        .map(|(subject, _)| subject)
        .collect();
    conflicts.sort_by(|a, b| a.units().cmp(b.units()));
    let mut document = vec![
        (Text::from_str("as_of"), Value::Str(as_of.clone())),
        (Text::from_str("due"), Value::Array(documents)),
    ];
    if !conflicts.is_empty() {
        document.push((
            Text::from_str("conflicts"),
            Value::Array(conflicts.into_iter().map(Value::Str).collect()),
        ));
    }
    Ok(Value::Object(document))
}

/// Audit an in-memory JSONL ledger string and return all defect messages.
pub fn check_str(jsonl: &str) -> Vec<String> {
    let (_, defects) = load_record_bytes(jsonl.as_bytes(), BUDGET_READ);
    defects.iter().map(|m| m.render_stderr()).collect()
}

/// Retrieve one claim and its chain from an in-memory JSONL ledger string.
pub fn get_from_str(jsonl: &str, claim_id: &str) -> Result<Value, StoreError> {
    let (claims, defects) = load_record_bytes(jsonl.as_bytes(), BUDGET_READ_NARROW);
    require_sound(&defects)?;
    get_from_claims(&claims, &Text::from_str(claim_id))
}

/// Query live claims and conflicts for `key` over an in-memory JSONL ledger string.
pub fn subject_from_str(jsonl: &str, key: &str) -> Result<Value, StoreError> {
    let (claims, defects) = load_record_bytes(jsonl.as_bytes(), BUDGET_READ_NARROW);
    require_sound(&defects)?;
    subject_from_claims(&claims, &Text::from_str(key))
}

/// List live claims due on or before `as_of` over an in-memory JSONL ledger string.
pub fn due_from_str(jsonl: &str, as_of: &str) -> Result<Value, StoreError> {
    let as_of_text = Text::from_str(as_of);
    if !is_iso_date_text(&as_of_text) {
        return Err(named(msg_with(
            "the supplied date is not an ISO date, ",
            &as_of_text,
            "",
        )));
    }
    let (claims, defects) = load_record_bytes(jsonl.as_bytes(), BUDGET_READ);
    require_sound(&defects)?;
    due_from_claims(&claims, &as_of_text)
}

/// Validate and append one claim onto an in-memory JSONL ledger string, returning `(claim_id, updated_jsonl)`.
pub fn add_to_str(jsonl: &str, request: AddClaim) -> Result<(String, String), StoreError> {
    let (claims, defects) = load_record_bytes(jsonl.as_bytes(), BUDGET_READ_NARROW);
    require_sound(&defects)?;
    let (claim_id, stored) = build_claim_for_add(&claims, request)?;
    let line_bytes = emit::dumps_line(&stored, Mode::Strict).map_err(|_| StoreError::Crash)?;
    let line = String::from_utf8(line_bytes).map_err(|_| StoreError::Crash)?;
    let mut updated = jsonl.to_string();
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&line);
    updated.push('\n');
    Ok((claim_id, updated))
}

/// Inspect an in-memory JSONL ledger string, returning soundness defects,
/// parsed claims with live/superseded status and resolved subjects, and
/// any per-subject live conflicts.
pub fn inspect_str(jsonl: &str) -> Value {
    let (claims, defects) = load_record_bytes(jsonl.as_bytes(), BUDGET_READ);
    let defect_vals: Vec<Value> = defects
        .iter()
        .map(|m| Value::Str(Text::from_str(&m.render_stderr())))
        .collect();
    let by_id = index_by_id(&claims);
    let superseded = superseded_set(&claims);
    let mut subject_counts: HashMap<Vec<u16>, (Text, usize)> = HashMap::new();
    let mut claim_entries: Vec<Value> = Vec::with_capacity(claims.len());
    for (position, claim) in claims.iter().enumerate() {
        let live = !is_superseded(&superseded, claim);
        let chain = build_chain_indexed(&by_id, claim).unwrap_or_else(|_| vec![claim.clone()]);
        let answered = answers(claim, &chain);
        if live {
            for subj in &answered {
                subject_counts
                    .entry(subj.units().to_vec())
                    .and_modify(|(_, c)| *c += 1)
                    .or_insert((subj.clone(), 1));
            }
        }
        claim_entries.push(Value::Object(vec![
            (Text::from_str("position"), Value::Int(position.to_string())),
            (Text::from_str("live"), Value::Bool(live)),
            (
                Text::from_str("answers"),
                Value::Array(answered.into_iter().map(Value::Str).collect()),
            ),
            (Text::from_str("claim"), claim.clone()),
        ]));
    }
    let mut subjects: Vec<Text> = Vec::new();
    let mut conflicts: Vec<Text> = Vec::new();
    for (subj, count) in subject_counts.into_values() {
        if count > 1 {
            conflicts.push(subj.clone());
        }
        subjects.push(subj);
    }
    subjects.sort_by(|a, b| a.units().cmp(b.units()));
    conflicts.sort_by(|a, b| a.units().cmp(b.units()));
    Value::Object(vec![
        (Text::from_str("sound"), Value::Bool(defects.is_empty())),
        (Text::from_str("defects"), Value::Array(defect_vals)),
        (
            Text::from_str("claim_count"),
            Value::Int(claims.len().to_string()),
        ),
        (
            Text::from_str("subjects"),
            Value::Array(subjects.into_iter().map(Value::Str).collect()),
        ),
        (
            Text::from_str("conflicts"),
            Value::Array(conflicts.into_iter().map(Value::Str).collect()),
        ),
        (Text::from_str("claims"), Value::Array(claim_entries)),
    ])
}

/// An append only claim store backed by one JSONL record file.
#[cfg(not(target_arch = "wasm32"))]
pub struct Store {
    pub path: RecPath,
}

#[cfg(not(target_arch = "wasm32"))]
impl Store {
    /// A store over the record at `path`. Nothing is read or created until a method is called.
    pub fn new(path: RecPath) -> Store {
        Store { path }
    }

    /// pathlib's exists(): a missing path is false,
    /// and so are the errnos CPython's ignore set
    /// names (ENOENT, ENOTDIR, EBADF, ELOOP); any
    /// other OS error propagates the way the
    /// interpreter's does, with the path in its
    /// rendering (a file name past the OS limit is
    /// the case that reaches it, probed).
    fn exists(&self) -> Result<bool, StoreError> {
        match std::fs::metadata(&self.path.os) {
            Ok(_) => Ok(true),
            Err(error) => match error.raw_os_error() {
                #[cfg(unix)]
                Some(2) | Some(20) | Some(9) | Some(util::ELOOP) => Ok(false),
                #[cfg(not(unix))]
                Some(2) | Some(3) | Some(6) | Some(267) | Some(1921) => Ok(false),
                Some(errno) => Err(named(os_error_with_path(errno, &error, &self.path.display))),
                None => Err(named(Msg::str(&error.to_string()))),
            },
        }
    }

    fn load(&self) -> Result<Vec<Value>, StoreError> {
        if !self.exists()? {
            return Ok(Vec::new());
        }
        let (claims, defects) = load_record(&self.path, BUDGET_READ_NARROW);
        require_sound(&defects)?;
        Ok(claims)
    }

    /// Append one verified claim to the record under an exclusive advisory lock,
    /// returning its position-bound `claim-<16hex>` identifier.
    pub fn add(&self, request: AddClaim) -> Result<String, StoreError> {
        let _lock = acquire_add_lock(&self.path.os)?;
        let claims = self.load()?;
        let (claim_id, stored) = build_claim_for_add(&claims, request)?;
        self.append(&stored)?;
        Ok(claim_id)
    }

    fn append(&self, stored: &Value) -> Result<(), StoreError> {
        let mut prefix: &[u8] = b"";
        let exists = self.exists()?;
        let opened = (|| -> Result<std::fs::File, std::io::Error> {
            if exists {
                let metadata = std::fs::metadata(&self.path.os)?;
                if metadata.len() > 0 {
                    let mut handle = std::fs::File::open(&self.path.os)?;
                    handle.seek(SeekFrom::End(-1))?;
                    let mut tail = [0u8; 1];
                    handle.read_exact(&mut tail)?;
                    if tail != *b"\n" {
                        prefix = b"\n";
                    }
                }
            }
            std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&self.path.os)
        })();
        let mut handle = match opened {
            Ok(handle) => handle,
            Err(error) => return Err(self.append_error(&error)),
        };
        // The Python renders its line before opening
        // the file but writes through the text layer,
        // so a line holding a lone surrogate fails at
        // the write, after the open has created the
        // file, and nothing lands. The port renders at
        // this point, under the strict mode.
        let mut line = match emit::dumps_line(stored, Mode::Strict) {
            Ok(line) => line,
            Err(_) => return Err(StoreError::Crash),
        };
        line.push(b'\n');
        // OR-12: the write itself is one operation,
        // the prefix and the line in a single call,
        // the way the Python writes prefix + line.
        let mut bytes = prefix.to_vec();
        bytes.extend_from_slice(&line);
        let written = handle.write_all(&bytes).and_then(|_| handle.flush());
        match written {
            Ok(()) => Ok(()),
            Err(error) => Err(self.append_error(&error)),
        }
    }

    fn append_error(&self, error: &std::io::Error) -> StoreError {
        let mut message = Msg::str("cannot append to the record, ");
        message.push_msg(&self.path.display);
        message.push_str(": ");
        message.push_str(&util::strerror_text(error));
        named(message)
    }

    /// The claim with id `claim_id` and its supersession chain, as the `get` view. Refuses by name when no claim has that id.
    pub fn get(&self, claim_id: &Text) -> Result<Value, StoreError> {
        let claims = self.load()?;
        get_from_claims(&claims, claim_id)
    }

    /// Every live claim whose chain answers to the subject `key`, as the `subject` view. Superseded claims appear only inside the chains of the claims that replaced them.
    pub fn subject(&self, key: &Text) -> Result<Value, StoreError> {
        let claims = self.load()?;
        subject_from_claims(&claims, key)
    }

    /// The live claims whose `due` date is on or before `as_of`, sorted by due date and then by position, as the `due` view. Refuses by name when `as_of` is not an ISO date. A claim that has been superseded is no longer due.
    pub fn due(&self, as_of: &Text) -> Result<Value, StoreError> {
        if !is_iso_date_text(as_of) {
            return Err(named(msg_with(
                "the supplied date is not an ISO date, ",
                as_of,
                "",
            )));
        }
        // OR-13b, without a race: the load itself
        // reports an unreadable record as a defect, so
        // a record missing at load time refuses here
        // by name instead of answering empty.
        let (claims, defects) = load_record(&self.path, BUDGET_READ);
        require_sound(&defects)?;
        due_from_claims(&claims, as_of)
    }

    /// Audit the whole record and return every defect found. An empty list means the record is sound. Refuses by name when the record does not exist.
    ///
    /// Most defects name the line they were found on. Two concern the record as a whole and carry no line number. One is a record that cannot be read. The other is a record that is not valid UTF-8.
    pub fn check(&self) -> Result<Vec<Msg>, StoreError> {
        if !self.exists()? {
            let mut message = Msg::str("no such record, ");
            message.push_msg(&self.path.display);
            return Err(named(message));
        }
        let (_, defects) = load_record(&self.path, BUDGET_READ);
        Ok(defects)
    }
}

fn strip_line_prefix(defect: &Msg) -> Msg {
    // The Python raises the first defect's text past
    // its "line N: " prefix: a split on the first
    // colon space, keeping the rest.
    let units = &defect.0;
    let mut index = 0;
    while index + 1 < units.len() {
        if units[index] == b':' as u16 && units[index + 1] == b' ' as u16 {
            return Msg(units[index + 2..].to_vec());
        }
        index += 1;
    }
    defect.clone()
}
