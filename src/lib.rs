use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};
use wox_plugin::{
    export_wox_plugin, Context, CopyParams, InitParams, InvokePluginToolHandlerOption,
    InvokePluginToolHandlerResult, LogLevel, PlainQuery, PluginResult, Query, QueryResponse,
    QueryResult, QueryResultAction, QueryResultTail, RefreshQueryParam, ShowToastMsgOption,
    WoxApi, WoxImage, WoxPlugin,
};

const MAX_COUNT: i64 = 100;
const MIN_PASSWORD_LENGTH: i64 = 4;
const MAX_PASSWORD_LENGTH: i64 = 128;
const MIN_HEX_LENGTH: i64 = 2;
const MAX_HEX_LENGTH: i64 = 128;
const DEFAULT_COUNT: i64 = 1;
const DEFAULT_NUMBER_MIN: f64 = 1.0;
const DEFAULT_NUMBER_MAX: f64 = 100.0;
const DEFAULT_PASSWORD_LENGTH: i64 = 16;
const DEFAULT_PASSWORD_CHARSET: &str = "all";
// 2000-01-01T00:00:00Z in epoch milliseconds: default lower bound of random dates.
const DEFAULT_DATE_START_MS: i64 = 946_684_800_000;

const SETTING_DEFAULT_COUNT: &str = "default_count";
const SETTING_NUMBER_MIN: &str = "number_min";
const SETTING_NUMBER_MAX: &str = "number_max";
const SETTING_PASSWORD_LENGTH: &str = "password_length";
const SETTING_PASSWORD_CHARSET: &str = "password_charset";
const SETTING_DATE_FORMAT: &str = "date_format";

const TOOL_GENERATE: &str = "generate_random_data";

const COPY_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>"#;
const JSON_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9 4c-4 0-1 8-6 8 5 0 2 8 6 8M15 4c4 0 1 8 6 8-5 0-2 8-6 8"/></svg>"#;
const CSV_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5h16v14H4zM4 10h16M4 14.5h16M10 5v14"/></svg>"#;
const REFRESH_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 11a8 8 0 1 0-2.34 5.66M20 4v7h-7"/></svg>"#;
const EXECUTE_ICON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--wox-theme-icon-color)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2 4.5 13.5h5.5L9 22l10-13h-6z"/></svg>"#;

const FIRST_NAMES: [&str; 30] = [
    "Ava", "Noah", "Mia", "Liam", "Zoe", "Ethan", "Luna", "Owen", "Ivy", "Caleb", "Nora", "Julian",
    "Chloe", "Leo", "Hannah", "Miles", "Ruby", "Felix", "Ella", "Kai", "Sofia", "Hugo", "Alice",
    "Theo", "Grace", "Nolan", "Clara", "Adrian", "Quinn", "Iris",
];
const LAST_NAMES: [&str; 30] = [
    "Walker", "Nguyen", "Patel", "Garcia", "Kim", "Silva", "Andersen", "Rossi", "Müller", "Sato",
    "Cohen", "Dubois", "Khan", "Okafor", "Berg", "Costa", "Novak", "Ibrahim", "Larsen", "Moreau",
    "Singh", "Nakamura", "Almeida", "Petrov", "Johansson", "Fernandez", "O'Neil", "Brooks", "Hayes",
    "Reed",
];
const EMAIL_DOMAINS: [&str; 5] = [
    "example.com",
    "example.org",
    "example.net",
    "mail.test",
    "inbox.dev",
];
const URL_HOSTS: [&str; 4] = ["example.com", "example.org", "demo.test", "sample.dev"];
const URL_PATHS: [&str; 8] = [
    "alpha", "bravo", "catalog", "docs", "items", "profile", "search", "status",
];
const LOREM_WORDS: [&str; 50] = [
    "lorem", "ipsum", "dolor", "sit", "amet", "consectetur", "adipiscing", "elit", "sed", "do",
    "eiusmod", "tempor", "incididunt", "ut", "labore", "et", "dolore", "magna", "aliqua", "enim",
    "minim", "veniam", "quis", "nostrud", "exercitation", "ullamco", "laboris", "nisi", "aliquip",
    "ex", "ea", "commodo", "consequat", "duis", "aute", "irure", "in", "reprehenderit",
    "voluptate", "velit", "esse", "cillum", "fugiat", "nulla", "pariatur", "excepteur", "sint",
    "occaecat", "cupidatat", "non",
];
const COUNTRIES: [(&str, &str); 20] = [
    ("United States", "US"),
    ("China", "CN"),
    ("Japan", "JP"),
    ("Germany", "DE"),
    ("United Kingdom", "GB"),
    ("France", "FR"),
    ("Canada", "CA"),
    ("Australia", "AU"),
    ("Brazil", "BR"),
    ("India", "IN"),
    ("South Korea", "KR"),
    ("Italy", "IT"),
    ("Spain", "ES"),
    ("Netherlands", "NL"),
    ("Sweden", "SE"),
    ("Norway", "NO"),
    ("Singapore", "SG"),
    ("Mexico", "MX"),
    ("South Africa", "ZA"),
    ("New Zealand", "NZ"),
];

const CHARSET_ALL: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*_-+=?";
const CHARSET_ALNUM: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const CHARSET_LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const CHARSET_DIGITS: &str = "0123456789";
const CHARSET_HEX: &str = "0123456789abcdef";

/// Returns the alphabet for a password charset key, or None for unknown keys.
fn charset_chars(key: &str) -> Option<&'static str> {
    match key {
        "all" => Some(CHARSET_ALL),
        "alnum" => Some(CHARSET_ALNUM),
        "letters" => Some(CHARSET_LETTERS),
        "digits" => Some(CHARSET_DIGITS),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Formats
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Number,
    Uuid,
    Password,
    Email,
    Name,
    Phone,
    Color,
    Date,
    Ip,
    Mac,
    Url,
    Bool,
    Hex,
    Lorem,
    Words,
    Sentences,
    Paragraphs,
    Country,
}

/// Static description of a format: canonical id, display label and extra aliases.
struct FormatInfo {
    format: Format,
    id: &'static str,
    label: &'static str,
    aliases: &'static [&'static str],
}

const FORMATS: [FormatInfo; 18] = [
    FormatInfo { format: Format::Number, id: "number", label: "number", aliases: &["num", "int", "integer"] },
    FormatInfo { format: Format::Uuid, id: "uuid", label: "UUID", aliases: &["guid"] },
    FormatInfo { format: Format::Password, id: "password", label: "password", aliases: &["pwd", "pass"] },
    FormatInfo { format: Format::Email, id: "email", label: "email", aliases: &["mail"] },
    FormatInfo { format: Format::Name, id: "name", label: "name", aliases: &[] },
    FormatInfo { format: Format::Phone, id: "phone", label: "phone", aliases: &["tel"] },
    FormatInfo { format: Format::Color, id: "color", label: "color", aliases: &["hexcolor", "colour"] },
    FormatInfo { format: Format::Date, id: "date", label: "date", aliases: &[] },
    FormatInfo { format: Format::Ip, id: "ip", label: "IP", aliases: &["ipv4", "ipv6"] },
    FormatInfo { format: Format::Mac, id: "mac", label: "MAC", aliases: &[] },
    FormatInfo { format: Format::Url, id: "url", label: "URL", aliases: &[] },
    FormatInfo { format: Format::Bool, id: "bool", label: "boolean", aliases: &["boolean"] },
    FormatInfo { format: Format::Hex, id: "hex", label: "hex", aliases: &[] },
    FormatInfo { format: Format::Lorem, id: "lorem", label: "lorem", aliases: &["ipsum"] },
    FormatInfo { format: Format::Words, id: "words", label: "words", aliases: &["word"] },
    FormatInfo { format: Format::Sentences, id: "sentences", label: "sentences", aliases: &["sentence"] },
    FormatInfo { format: Format::Paragraphs, id: "paragraphs", label: "paragraphs", aliases: &["paragraph", "para"] },
    FormatInfo { format: Format::Country, id: "country", label: "country", aliases: &[] },
];

/// Formats shown as samples when the query is empty.
const CATALOG_FORMATS: [Format; 11] = [
    Format::Number,
    Format::Uuid,
    Format::Password,
    Format::Email,
    Format::Name,
    Format::Color,
    Format::Phone,
    Format::Date,
    Format::Words,
    Format::Sentences,
    Format::Paragraphs,
];

fn format_info(format: Format) -> &'static FormatInfo {
    FORMATS
        .iter()
        .find(|info| info.format == format)
        .expect("every format has an info entry")
}

/// Resolves a command, alias or canonical id to a format.
fn resolve_format(token: &str) -> Option<Format> {
    let key = token.trim().to_lowercase();
    if key.is_empty() {
        return None;
    }
    FORMATS
        .iter()
        .find(|info| info.id == key || info.aliases.contains(&key.as_str()))
        .map(|info| info.format)
}

/// Returns formats whose id, label or alias starts with the given token.
fn filter_commands(token: &str) -> Vec<&'static FormatInfo> {
    let needle = token.trim().to_lowercase();
    FORMATS
        .iter()
        .filter(|info| {
            needle.is_empty()
                || info.id.starts_with(&needle)
                || info.label.to_lowercase().starts_with(&needle)
                || info.aliases.iter().any(|alias| alias.starts_with(&needle))
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DateFormat {
    Iso,
    Datetime,
    Unix,
}

impl DateFormat {
    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().as_str() {
            "iso" => Some(Self::Iso),
            "datetime" => Some(Self::Datetime),
            "unix" => Some(Self::Unix),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UuidStyle {
    Standard,
    NoDash,
    Braces,
    Urn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NameStyle {
    Full,
    First,
    Last,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoremUnit {
    Words,
    Sentences,
    Paragraphs,
}

// ---------------------------------------------------------------------------
// Randomness
// ---------------------------------------------------------------------------

/// SplitMix64 PRNG seeded from std's per-process hash keys and the wall clock.
/// Values are for sample data only and are not cryptographically secure.
struct Rng {
    state: u64,
}

impl Rng {
    fn new() -> Self {
        let mut hasher = RandomState::new().build_hasher();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        hasher.write_u64(nanos);
        Self::with_seed(hasher.finish())
    }

    fn with_seed(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform integer in the inclusive range; swapped bounds are accepted.
    fn int(&mut self, a: i64, b: i64) -> i64 {
        let (lo, hi) = if b < a { (b, a) } else { (a, b) };
        if lo == hi {
            return lo;
        }
        let span = (hi as i128 - lo as i128 + 1) as u128;
        let offset = (self.next_u64() as u128 % span) as i128;
        (lo as i128 + offset) as i64
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| (self.next_u64() >> 32) as u8).collect()
    }

    fn uuid(&mut self) -> String {
        let mut b = self.bytes(16);
        b[6] = (b[6] & 0x0f) | 0x40;
        b[8] = (b[8] & 0x3f) | 0x80;
        let hex: String = b.iter().map(|byte| format!("{byte:02x}")).collect();
        format!(
            "{}-{}-{}-{}-{}",
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..32]
        )
    }

    fn pick<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        &list[self.int(0, list.len() as i64 - 1) as usize]
    }

    fn string_from(&mut self, alphabet: &str, length: usize) -> String {
        let chars: Vec<char> = alphabet.chars().collect();
        (0..length).map(|_| *self.pick(&chars)).collect()
    }
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

/// Raw setting strings as stored by Wox.
#[derive(Debug, Clone, Default)]
struct RawSettings {
    default_count: String,
    number_min: String,
    number_max: String,
    password_length: String,
    password_charset: String,
    date_format: String,
}

#[derive(Debug, Clone, PartialEq)]
struct Settings {
    default_count: i64,
    number_min: f64,
    number_max: f64,
    password_length: i64,
    password_charset: String,
    date_format: DateFormat,
}

impl Settings {
    fn to_raw(&self) -> RawSettings {
        RawSettings {
            default_count: self.default_count.to_string(),
            number_min: self.number_min.to_string(),
            number_max: self.number_max.to_string(),
            password_length: self.password_length.to_string(),
            password_charset: self.password_charset.clone(),
            date_format: match self.date_format {
                DateFormat::Iso => "iso",
                DateFormat::Datetime => "datetime",
                DateFormat::Unix => "unix",
            }
            .to_string(),
        }
    }
}

/// Mirrors JavaScript parseInt: leading integer prefix, saturating on overflow.
fn parse_integer(text: &str) -> Option<i64> {
    let s = text.trim();
    let (negative, digits) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let digits: String = digits.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    let value = digits.parse::<i64>().unwrap_or(i64::MAX);
    Some(if negative { -value } else { value })
}

fn parse_number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Returns the clamped count and whether it was capped at MAX_COUNT.
fn clamp_count(text: &str, fallback: i64) -> (i64, bool) {
    match parse_integer(text) {
        Some(v) if v >= 1 => {
            if v > MAX_COUNT {
                (MAX_COUNT, true)
            } else {
                (v, false)
            }
        }
        _ => (fallback, false),
    }
}

/// Validates raw setting strings and falls back to defaults for bad values.
fn normalize_settings(raw: &RawSettings) -> Settings {
    let (default_count, _) = clamp_count(&raw.default_count, DEFAULT_COUNT);
    let mut min = parse_number(&raw.number_min).unwrap_or(DEFAULT_NUMBER_MIN);
    let mut max = parse_number(&raw.number_max).unwrap_or(DEFAULT_NUMBER_MAX);
    if min > max {
        std::mem::swap(&mut min, &mut max);
    }
    let password_length = parse_integer(&raw.password_length)
        .unwrap_or(DEFAULT_PASSWORD_LENGTH)
        .clamp(MIN_PASSWORD_LENGTH, MAX_PASSWORD_LENGTH);
    let charset = raw.password_charset.to_lowercase();
    let password_charset = if charset_chars(&charset).is_some() {
        charset
    } else {
        DEFAULT_PASSWORD_CHARSET.to_string()
    };
    Settings {
        default_count,
        number_min: min,
        number_max: max,
        password_length,
        password_charset,
        date_format: DateFormat::parse(&raw.date_format).unwrap_or(DateFormat::Iso),
    }
}

// ---------------------------------------------------------------------------
// Request parsing
// ---------------------------------------------------------------------------

/// Values typed into the query hint argument slots.
#[derive(Debug, Clone, Default)]
struct Hints {
    count: String,
    range: String,
    length: String,
}

#[derive(Debug, Clone)]
struct Request {
    format: Format,
    count: i64,
    count_specified: bool,
    capped: bool,
    min: f64,
    max: f64,
    is_float: bool,
    length: i64,
    charset: String,
    uuid_style: UuidStyle,
    name_style: NameStyle,
    ipv6: bool,
    lorem_unit: LoremUnit,
    date_format: DateFormat,
    start_ms: i64,
    end_ms: i64,
}

enum Parsed {
    Catalog,
    Commands { matches: Vec<&'static FormatInfo> },
    Unknown { token: String },
    Generate(Request),
}

fn is_count_token(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

/// Consumes `-?\d+(\.\d+)?` starting at `pos` and returns the end index.
fn scan_number(bytes: &[u8], pos: usize) -> Option<usize> {
    let mut i = pos;
    if bytes.get(i) == Some(&b'-') {
        i += 1;
    }
    let digits_start = i;
    while bytes.get(i).is_some_and(|b| b.is_ascii_digit()) {
        i += 1;
    }
    if i == digits_start {
        return None;
    }
    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(|b| b.is_ascii_digit()) {
        i += 1;
        while bytes.get(i).is_some_and(|b| b.is_ascii_digit()) {
            i += 1;
        }
    }
    Some(i)
}

/// Parses `min<sep>max` where sep is `-`, `~`, `..` or `to`. Returns (min, max, is_float).
fn parse_range_token(text: &str) -> Option<(f64, f64, bool)> {
    let raw = text.trim();
    let bytes = raw.as_bytes();
    let first_end = scan_number(bytes, 0)?;
    let mut i = first_end;
    while bytes.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
        i += 1;
    }
    let rest = &raw[i..];
    let sep_len = if rest.starts_with("..") {
        2
    } else if rest.starts_with('-') || rest.starts_with('~') {
        1
    } else if rest.len() >= 2 && rest[..2].eq_ignore_ascii_case("to") {
        2
    } else {
        return None;
    };
    i += sep_len;
    while bytes.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
        i += 1;
    }
    let second_start = i;
    let second_end = scan_number(bytes, second_start)?;
    if second_end != bytes.len() {
        return None;
    }
    let a_text = &raw[..first_end];
    let b_text = &raw[second_start..second_end];
    let a = a_text.parse::<f64>().ok()?;
    let b = b_text.parse::<f64>().ok()?;
    let is_float = a_text.contains('.') || b_text.contains('.');
    Some((a.min(b), a.max(b), is_float))
}

/// Parses seconds-since-epoch milliseconds from `YYYY-MM-DD` or `YYYY`.
fn parse_date_token(text: &str) -> Option<i64> {
    let raw = text.trim();
    let b = raw.as_bytes();
    let all_digits = |s: &[u8]| s.iter().all(|c| c.is_ascii_digit());
    if b.len() == 10 && b[4] == b'-' && b[7] == b'-' && all_digits(&b[0..4]) && all_digits(&b[5..7]) && all_digits(&b[8..10]) {
        let year: i64 = raw[0..4].parse().ok()?;
        let month: i64 = raw[5..7].parse().ok()?;
        let day: i64 = raw[8..10].parse().ok()?;
        if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        return Some(days_from_civil(year, month, day) * 86_400_000);
    }
    if b.len() == 4 && all_digits(b) {
        let year: i64 = raw.parse().ok()?;
        return Some(days_from_civil(year, 1, 1) * 86_400_000);
    }
    None
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of days_from_civil: returns (year, month, day).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn format_date_value(ms: i64, format: DateFormat) -> String {
    let secs = ms.div_euclid(1000);
    if format == DateFormat::Unix {
        return secs.to_string();
    }
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    if format == DateFormat::Datetime {
        return format!(
            "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}",
            rem / 3600,
            (rem % 3600) / 60,
            rem % 60
        );
    }
    format!("{y:04}-{m:02}-{d:02}")
}

/// Builds the request from the query's command, search text and hint slots.
fn parse_request(command: &str, search: &str, hints: &Hints, settings: &Settings, now_ms: i64) -> Parsed {
    let command = command.trim();
    let tokens: Vec<String> = search.split_whitespace().map(str::to_string).collect();
    let mut rest: &[String] = &tokens;

    let mut format = resolve_format(command);
    if format.is_none() {
        if let Some(first) = tokens.first() {
            if let Some(found) = resolve_format(first) {
                format = Some(found);
                rest = &tokens[1..];
            }
        }
    }

    let format = match format {
        Some(f) => f,
        None => {
            if tokens.first().is_some_and(|t| is_count_token(t)) {
                rest = &tokens;
                Format::Number
            } else if tokens.is_empty() && command.is_empty() {
                return Parsed::Catalog;
            } else {
                let token = tokens.first().map(String::as_str).unwrap_or(command);
                let matches = filter_commands(token);
                if !matches.is_empty() && command.is_empty() {
                    return Parsed::Commands { matches };
                }
                return Parsed::Unknown { token: token.to_string() };
            }
        }
    };

    Parsed::Generate(parse_format_args(format, rest, hints, settings, now_ms))
}

/// Applies count and format-specific arguments on top of the settings defaults.
fn parse_format_args(format: Format, tokens: &[String], hints: &Hints, settings: &Settings, now_ms: i64) -> Request {
    let mut index = 0;
    let mut capped = false;
    let mut count = settings.default_count;
    let mut count_specified = false;
    if is_count_token(&hints.count) {
        let (c, cap) = clamp_count(&hints.count, settings.default_count);
        count = c;
        capped = cap;
        count_specified = true;
    } else if tokens.first().is_some_and(|t| is_count_token(t)) {
        let (c, cap) = clamp_count(&tokens[0], settings.default_count);
        count = c;
        capped = cap;
        count_specified = true;
        index = 1;
    }
    let rest = &tokens[index..];
    let mut request = Request {
        format,
        count,
        count_specified,
        capped,
        min: settings.number_min,
        max: settings.number_max,
        is_float: false,
        length: settings.password_length,
        charset: settings.password_charset.clone(),
        uuid_style: UuidStyle::Standard,
        name_style: NameStyle::Full,
        ipv6: false,
        lorem_unit: match format {
            Format::Words => LoremUnit::Words,
            Format::Paragraphs => LoremUnit::Paragraphs,
            _ => LoremUnit::Sentences,
        },
        date_format: settings.date_format,
        start_ms: DEFAULT_DATE_START_MS,
        end_ms: now_ms,
    };

    match format {
        Format::Number => apply_number_args(&mut request, rest, &hints.range),
        Format::Password | Format::Hex => apply_length_args(&mut request, rest, &hints.length),
        Format::Uuid => apply_uuid_args(&mut request, rest),
        Format::Name => apply_name_args(&mut request, rest),
        Format::Ip => {
            let token = first_lower(rest);
            request.ipv6 = matches!(token.as_str(), "v6" | "ipv6" | "6");
        }
        Format::Lorem | Format::Words | Format::Sentences | Format::Paragraphs => {
            apply_lorem_args(&mut request, rest)
        }
        Format::Date => apply_date_args(&mut request, rest),
        _ => {}
    }
    request
}

fn first_lower(rest: &[String]) -> String {
    rest.first().map(|t| t.to_lowercase()).unwrap_or_default()
}

fn apply_range(request: &mut Request, range: (f64, f64, bool)) {
    request.min = range.0;
    request.max = range.1;
    request.is_float = range.2;
}

fn apply_number_args(request: &mut Request, rest: &[String], hint_range: &str) {
    if let Some(range) = parse_range_token(hint_range) {
        apply_range(request, range);
    }
    if rest.len() == 1 {
        if let Some(range) = parse_range_token(&rest[0]) {
            apply_range(request, range);
        } else if rest[0].eq_ignore_ascii_case("float") {
            request.is_float = true;
        }
    } else if rest.len() >= 2 {
        // Accept both a single range token ("1-6 float") and two bare numbers ("1 6").
        let joined = parse_range_token(&rest[0]).or_else(|| parse_range_token(&format!("{}-{}", rest[0], rest[1])));
        if let Some(range) = joined {
            apply_range(request, range);
        }
        if rest.iter().any(|t| t.eq_ignore_ascii_case("float")) {
            request.is_float = true;
        }
    }
    if request.min == request.max {
        request.is_float = false;
    }
}

fn apply_length_args(request: &mut Request, rest: &[String], hint_length: &str) {
    let (min, max) = if request.format == Format::Hex {
        (MIN_HEX_LENGTH, MAX_HEX_LENGTH)
    } else {
        (MIN_PASSWORD_LENGTH, MAX_PASSWORD_LENGTH)
    };
    let hinted = parse_integer(hint_length).unwrap_or(0);
    if hinted >= min {
        request.length = hinted.clamp(min, max);
    }
    if let Some(first) = rest.first().filter(|t| is_count_token(t)) {
        request.length = parse_integer(first).unwrap_or(request.length).clamp(min, max);
    }
    if let Some(token) = rest.iter().find(|t| charset_chars(&t.to_lowercase()).is_some()) {
        request.charset = token.to_lowercase();
    }
}

fn apply_uuid_args(request: &mut Request, rest: &[String]) {
    match first_lower(rest).as_str() {
        "n" | "nodash" | "compact" => request.uuid_style = UuidStyle::NoDash,
        "braces" | "b" => request.uuid_style = UuidStyle::Braces,
        "urn" => request.uuid_style = UuidStyle::Urn,
        _ => {}
    }
}

fn apply_name_args(request: &mut Request, rest: &[String]) {
    match first_lower(rest).as_str() {
        "first" | "given" => request.name_style = NameStyle::First,
        "last" | "family" | "surname" => request.name_style = NameStyle::Last,
        _ => {}
    }
}

fn apply_lorem_args(request: &mut Request, rest: &[String]) {
    match first_lower(rest).as_str() {
        "word" | "words" => request.lorem_unit = LoremUnit::Words,
        "paragraph" | "paragraphs" => request.lorem_unit = LoremUnit::Paragraphs,
        "sentence" | "sentences" => request.lorem_unit = LoremUnit::Sentences,
        _ => {}
    }
}

fn apply_date_args(request: &mut Request, rest: &[String]) {
    let mut rest = rest;
    if let Some(format) = rest.first().and_then(|t| {
        let lower = t.to_lowercase();
        matches!(lower.as_str(), "iso" | "datetime" | "unix")
            .then(|| DateFormat::parse(&lower))
            .flatten()
    }) {
        request.date_format = format;
        rest = &rest[1..];
    }
    let bounds = if rest.len() == 1 {
        let parts: Vec<&str> = rest[0].split(['/', ':']).collect();
        if parts.len() == 2 {
            parse_date_token(parts[0]).zip(parse_date_token(parts[1]))
        } else {
            None
        }
    } else if rest.len() >= 2 {
        parse_date_token(&rest[0]).zip(parse_date_token(&rest[1]))
    } else {
        None
    };
    if let Some((a, b)) = bounds {
        request.start_ms = a.min(b);
        request.end_ms = a.max(b);
    }
    if request.end_ms < request.start_ms {
        std::mem::swap(&mut request.start_ms, &mut request.end_ms);
    }
}

// ---------------------------------------------------------------------------
// Generation
// ---------------------------------------------------------------------------

/// JavaScript Math.round: halves round toward positive infinity.
fn js_round(value: f64) -> i64 {
    (value + 0.5).floor() as i64
}

fn format_uuid(value: &str, style: UuidStyle) -> String {
    match style {
        UuidStyle::NoDash => value.replace('-', ""),
        UuidStyle::Braces => format!("{{{value}}}"),
        UuidStyle::Urn => format!("urn:uuid:{value}"),
        UuidStyle::Standard => value.to_string(),
    }
}

fn generate_one(request: &Request, rng: &mut Rng) -> String {
    match request.format {
        Format::Number => {
            if request.is_float {
                let span = request.max - request.min;
                let ratio = rng.int(0, 1_000_000) as f64 / 1_000_000.0;
                let value = ((request.min + span * ratio) * 10_000.0).round() / 10_000.0;
                // Avoid printing "-0".
                (if value == 0.0 { 0.0 } else { value }).to_string()
            } else {
                rng.int(js_round(request.min), js_round(request.max)).to_string()
            }
        }
        Format::Uuid => format_uuid(&rng.uuid(), request.uuid_style),
        Format::Password => {
            let alphabet = charset_chars(&request.charset).unwrap_or(CHARSET_ALL);
            rng.string_from(alphabet, request.length as usize)
        }
        Format::Email => {
            let first = rng.pick(&FIRST_NAMES).to_lowercase();
            let last: String = rng
                .pick(&LAST_NAMES)
                .to_lowercase()
                .chars()
                .filter(|c| c.is_ascii_lowercase())
                .collect();
            let n = rng.int(1, 99);
            format!("{first}.{last}{n}@{}", rng.pick(&EMAIL_DOMAINS))
        }
        Format::Name => match request.name_style {
            NameStyle::First => rng.pick(&FIRST_NAMES).to_string(),
            NameStyle::Last => rng.pick(&LAST_NAMES).to_string(),
            NameStyle::Full => format!("{} {}", rng.pick(&FIRST_NAMES), rng.pick(&LAST_NAMES)),
        },
        Format::Phone => {
            let area = rng.int(200, 999);
            let prefix = rng.int(200, 999);
            let line = rng.int(1000, 9999);
            format!("+1 {area} {prefix} {line}")
        }
        Format::Color => {
            let b = rng.bytes(3);
            format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2])
        }
        Format::Date => format_date_value(rng.int(request.start_ms, request.end_ms), request.date_format),
        Format::Ip => {
            if request.ipv6 {
                let raw = rng.bytes(16);
                (0..8)
                    .map(|i| format!("{:x}", u16::from_be_bytes([raw[i * 2], raw[i * 2 + 1]])))
                    .collect::<Vec<_>>()
                    .join(":")
            } else {
                let raw = rng.bytes(4);
                format!("{}.{}.{}.{}", raw[0], raw[1], raw[2], raw[3])
            }
        }
        Format::Mac => rng
            .bytes(6)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(":"),
        Format::Url => format!(
            "https://{}/{}/{}",
            rng.pick(&URL_HOSTS),
            rng.pick(&URL_PATHS),
            rng.int(10, 9999)
        ),
        Format::Bool => (if rng.int(0, 1) == 1 { "true" } else { "false" }).to_string(),
        Format::Hex => rng.string_from(CHARSET_HEX, request.length as usize),
        Format::Lorem | Format::Words | Format::Sentences | Format::Paragraphs => generate_lorem(request.lorem_unit, rng),
        Format::Country => {
            let (name, code) = rng.pick(&COUNTRIES);
            format!("{name} ({code})")
        }
    }
}

fn generate_lorem(unit: LoremUnit, rng: &mut Rng) -> String {
    match unit {
        LoremUnit::Words => rng.pick(&LOREM_WORDS).to_string(),
        LoremUnit::Paragraphs => {
            let count = rng.int(3, 5);
            (0..count).map(|_| lorem_sentence(rng)).collect::<Vec<_>>().join(" ")
        }
        LoremUnit::Sentences => lorem_sentence(rng),
    }
}

/// Builds a capitalized sentence of 8-14 lorem words.
fn lorem_sentence(rng: &mut Rng) -> String {
    let count = rng.int(8, 14);
    let mut words: Vec<String> = (0..count).map(|_| rng.pick(&LOREM_WORDS).to_string()).collect();
    let mut chars = words[0].chars();
    if let Some(c) = chars.next() {
        words[0] = c.to_uppercase().collect::<String>() + chars.as_str();
    }
    format!("{}.", words.join(" "))
}

fn generate_values(request: &Request, rng: &mut Rng) -> Vec<String> {
    (0..request.count).map(|_| generate_one(request, rng)).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JoinStyle {
    Newline,
    Json,
    Csv,
}

fn join_values(values: &[String], style: JoinStyle) -> String {
    match style {
        JoinStyle::Json => {
            if values.len() == 1 {
                serde_json::to_string(&values[0]).unwrap_or_default()
            } else {
                serde_json::to_string(values).unwrap_or_default()
            }
        }
        JoinStyle::Csv => values.join(", "),
        JoinStyle::Newline => values.join("\n"),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(DEFAULT_DATE_START_MS)
}

// ---------------------------------------------------------------------------
// Plugin tool
// ---------------------------------------------------------------------------

/// Mirrors JavaScript String(value) for JSON argument values.
fn js_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Mirrors JavaScript Number(value); non-numeric values become "NaN" so they fall back to defaults.
fn js_number_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Number(n) => n.as_f64().map(|v| v.to_string()).unwrap_or_else(|| "NaN".into()),
        serde_json::Value::String(s) => parse_number(s).map(|v| v.to_string()).unwrap_or_else(|| "NaN".into()),
        _ => "NaN".to_string(),
    }
}

/// Generates values for the generate_random_data tool. Err carries the error message.
fn run_generate_tool(
    args: &serde_json::Map<String, serde_json::Value>,
    settings: &Settings,
    now_ms: i64,
    rng: &mut Rng,
) -> Result<(Format, Vec<String>), String> {
    let format_text = args.get("format").map(js_string).unwrap_or_default();
    let format = resolve_format(&format_text).ok_or_else(|| format!("Unknown format: {format_text}"))?;
    let mut raw = settings.to_raw();
    if let Some(v) = args.get("min") {
        raw.number_min = js_number_text(v);
    }
    if let Some(v) = args.get("max") {
        raw.number_max = js_number_text(v);
    }
    if let Some(v) = args.get("length") {
        raw.password_length = js_number_text(v);
    }
    let tokens: Vec<String> = args.get("count").map(|v| vec![js_string(v)]).unwrap_or_default();
    let request = parse_format_args(format, &tokens, &Hints::default(), &normalize_settings(&raw), now_ms);
    Ok((format, generate_values(&request, rng)))
}

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

#[derive(Default)]
struct RandomDataGeneratorPlugin;

fn plugin_icon() -> WoxImage {
    WoxImage::relative_path("images/app.svg")
}

fn translate_or(ctx: &Context, api: &WoxApi, key: &str, fallback: &str) -> String {
    let v = api.get_translation(ctx, key);
    if v.is_empty() || v == key {
        fallback.to_string()
    } else {
        v
    }
}

/// Reads and normalizes the plugin settings from Wox.
fn load_settings(ctx: &Context, api: &WoxApi) -> Settings {
    normalize_settings(&RawSettings {
        default_count: api.get_setting(ctx, SETTING_DEFAULT_COUNT),
        number_min: api.get_setting(ctx, SETTING_NUMBER_MIN),
        number_max: api.get_setting(ctx, SETTING_NUMBER_MAX),
        password_length: api.get_setting(ctx, SETTING_PASSWORD_LENGTH),
        password_charset: api.get_setting(ctx, SETTING_PASSWORD_CHARSET),
        date_format: api.get_setting(ctx, SETTING_DATE_FORMAT),
    })
}

/// Reads the text typed into a QueryHint argument slot.
fn hint_argument(query: &Query, id: &str) -> String {
    query
        .query_hint
        .as_ref()
        .and_then(|hint| hint.elements.iter().find(|e| e.id == id && e.kind == "argument"))
        .map(|e| e.value.trim().to_string())
        .unwrap_or_default()
}

fn copy_action(api: &WoxApi, ctx: &Context, id: String, name: &str, text: String, is_default: bool) -> QueryResultAction {
    api.action_with_id(ctx, id, name, move |act_ctx, act_api, _| {
        act_api.copy(act_ctx, CopyParams::text(&text));
        let msg = translate_or(act_ctx, act_api, "notify_copied", "Copied to clipboard");
        let _ = act_api.show_toast_msg(act_ctx, ShowToastMsgOption::new(msg));
    })
    .with_icon(WoxImage::svg(match name {
        "i18n:action_copy_json" => JSON_ICON_SVG,
        "i18n:action_copy_csv" => CSV_ICON_SVG,
        _ => COPY_ICON_SVG,
    }))
    .with_default(is_default)
}

fn regenerate_action(api: &WoxApi, ctx: &Context, id: String) -> QueryResultAction {
    api.action_with_id(ctx, id, "i18n:action_regenerate", |act_ctx, act_api, _| {
        act_api.refresh_query(act_ctx, RefreshQueryParam::default().preserve_selected_index(true));
    })
    .with_icon(WoxImage::svg(REFRESH_ICON_SVG))
    .with_prevent_hide(true)
}

/// Builds one result row with copy, JSON, CSV and regenerate actions.
fn value_result(api: &WoxApi, ctx: &Context, id: String, request: &Request, values: &[String], score: i64) -> QueryResult {
    let copy_text = if values.len() == 1 {
        values[0].clone()
    } else {
        join_values(values, JoinStyle::Newline)
    };
    let mut actions = vec![
        copy_action(api, ctx, format!("{id}-copy"), "i18n:action_copy", copy_text, true),
        copy_action(api, ctx, format!("{id}-json"), "i18n:action_copy_json", join_values(values, JoinStyle::Json), false),
    ];
    if values.len() > 1 {
        actions.push(copy_action(api, ctx, format!("{id}-csv"), "i18n:action_copy_csv", join_values(values, JoinStyle::Csv), false));
    }
    actions.push(regenerate_action(api, ctx, format!("{id}-regenerate")));

    let tails = if request.count_specified && request.count > 1 {
        let mut tail = QueryResultTail::text(format!("x{}", request.count));
        if request.capped {
            let tip = translate_or(ctx, api, "capped_sub", "Count capped at %s").replacen("%s", &MAX_COUNT.to_string(), 1);
            tail = tail.with_tooltip(tip);
        }
        vec![tail]
    } else {
        Vec::new()
    };
    QueryResult::new(format_info(request.format).label)
        .with_id(id)
        .with_subtitle(values.first().cloned().unwrap_or_default())
        .with_icon(plugin_icon())
        .with_score(score)
        .with_tails(tails)
        .with_actions(actions)
}

impl RandomDataGeneratorPlugin {
    fn catalog_results(&self, ctx: &Context, api: &WoxApi, settings: &Settings, rng: &mut Rng) -> Vec<QueryResult> {
        CATALOG_FORMATS
            .iter()
            .map(|&format| {
                let mut request = parse_format_args(format, &[], &Hints::default(), settings, now_ms());
                request.count = 1;
                request.count_specified = false;
                let values = generate_values(&request, rng);
                let id = format!("catalog-{}", format_info(format).id);
                value_result(api, ctx, id, &request, &values, 80)
            })
            .collect()
    }

    /// Lists matching commands; selecting one rewrites the query to `<trigger> <command> `.
    fn command_results(&self, ctx: &Context, api: &WoxApi, query: &Query, matches: &[&'static FormatInfo]) -> Vec<QueryResult> {
        let trigger = if query.trigger_keyword.trim().is_empty() {
            "random".to_string()
        } else {
            query.trigger_keyword.trim().to_string()
        };
        matches
            .iter()
            .enumerate()
            .map(|(index, info)| {
                let query_text = format!("{trigger} {} ", info.id);
                let action = api
                    .action_with_id(ctx, format!("use-{}", info.id), "i18n:action_select", move |act_ctx, act_api, _| {
                        act_api.change_query(act_ctx, PlainQuery::input(query_text.clone()));
                    })
                    .with_icon(WoxImage::svg(EXECUTE_ICON_SVG))
                    .with_default(true)
                    .with_prevent_hide(true);
                QueryResult::new(info.id)
                    .with_id(format!("command-{}", info.id))
                    .with_icon(plugin_icon())
                    .with_score(100 - index as i64)
                    .with_actions(vec![action])
            })
            .collect()
    }
}

impl WoxPlugin for RandomDataGeneratorPlugin {
    fn init(&mut self, _ctx: &Context, _api: &WoxApi, _params: InitParams) -> PluginResult<()> {
        Ok(())
    }

    fn query(&mut self, ctx: &Context, api: &WoxApi, query: Query) -> PluginResult<QueryResponse> {
        let settings = load_settings(ctx, api);
        let hints = Hints {
            count: hint_argument(&query, "count"),
            range: hint_argument(&query, "range"),
            length: hint_argument(&query, "length"),
        };
        let mut rng = Rng::new();
        let results = match parse_request(&query.command, &query.search, &hints, &settings, now_ms()) {
            Parsed::Catalog => self.catalog_results(ctx, api, &settings, &mut rng),
            Parsed::Commands { matches } => self.command_results(ctx, api, &query, &matches),
            Parsed::Unknown { token } => {
                let title = translate_or(ctx, api, "unknown_title", "Unknown format: %s").replacen("%s", &token, 1);
                vec![QueryResult::new(title).with_icon(plugin_icon()).with_score(10)]
            }
            Parsed::Generate(request) => {
                let values = generate_values(&request, &mut rng);
                api.log(
                    ctx,
                    LogLevel::Info,
                    format!("generated format={} count={}", format_info(request.format).id, values.len()),
                );
                vec![value_result(api, ctx, format!("{}-0", format_info(request.format).id), &request, &values, 100)]
            }
        };
        Ok(QueryResponse::from_results(results))
    }

    fn on_manifest_tool(
        &mut self,
        ctx: &Context,
        api: &WoxApi,
        handler: &str,
        option: InvokePluginToolHandlerOption,
    ) -> InvokePluginToolHandlerResult {
        if handler != TOOL_GENERATE {
            return InvokePluginToolHandlerResult::err("TOOL_NOT_FOUND", format!("unhandled manifest tool handler: {handler}"));
        }
        let settings = load_settings(ctx, api);
        match run_generate_tool(&option.arguments, &settings, now_ms(), &mut Rng::new()) {
            Ok((format, values)) => {
                let mut output = serde_json::Map::new();
                output.insert("format".into(), serde_json::Value::String(format_info(format).id.to_string()));
                output.insert("values".into(), serde_json::json!(values));
                InvokePluginToolHandlerResult::ok(output)
            }
            Err(message) => InvokePluginToolHandlerResult::err("INVALID_ARGUMENTS", message),
        }
    }
}

export_wox_plugin!(RandomDataGeneratorPlugin);

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Settings {
        normalize_settings(&RawSettings {
            default_count: "1".into(),
            number_min: "1".into(),
            number_max: "100".into(),
            password_length: "16".into(),
            password_charset: "all".into(),
            date_format: "iso".into(),
        })
    }

    fn request(command: &str, search: &str) -> Request {
        match parse_request(command, search, &Hints::default(), &defaults(), 1_700_000_000_000) {
            Parsed::Generate(r) => r,
            _ => panic!("expected generate request for {command:?} {search:?}"),
        }
    }

    fn toks(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn resolves_aliases() {
        assert_eq!(resolve_format("GUID"), Some(Format::Uuid));
        assert_eq!(resolve_format(" para "), Some(Format::Paragraphs));
        assert_eq!(resolve_format("ipv6"), Some(Format::Ip));
        assert_eq!(resolve_format("nope"), None);
        assert_eq!(resolve_format(""), None);
    }

    #[test]
    fn filters_commands_by_prefix_label_and_alias() {
        let ids = |t: &str| filter_commands(t).iter().map(|i| i.id).collect::<Vec<_>>();
        assert_eq!(ids("pa"), vec!["password", "paragraphs"]);
        assert_eq!(ids("gu"), vec!["uuid"]);
        assert_eq!(ids("").len(), 18);
        assert!(ids("zzz").is_empty());
    }

    #[test]
    fn clamps_counts() {
        assert_eq!(clamp_count("5", 1), (5, false));
        assert_eq!(clamp_count("500", 1), (100, true));
        assert_eq!(clamp_count("0", 3), (3, false));
        assert_eq!(clamp_count("abc", 2), (2, false));
        assert_eq!(clamp_count("99999999999999999999999", 1), (100, true));
    }

    #[test]
    fn normalizes_settings() {
        let s = normalize_settings(&RawSettings {
            default_count: "1000".into(),
            number_min: "50".into(),
            number_max: "10".into(),
            password_length: "2".into(),
            password_charset: "DIGITS".into(),
            date_format: "bogus".into(),
        });
        assert_eq!(s.default_count, 100);
        assert_eq!((s.number_min, s.number_max), (10.0, 50.0));
        assert_eq!(s.password_length, 4);
        assert_eq!(s.password_charset, "digits");
        assert_eq!(s.date_format, DateFormat::Iso);
        let d = normalize_settings(&RawSettings::default());
        assert_eq!(d.number_max, 100.0);
        assert_eq!(d.password_length, 16);
        assert_eq!(d.password_charset, "all");
    }

    #[test]
    fn parses_range_tokens() {
        assert_eq!(parse_range_token("1-100"), Some((1.0, 100.0, false)));
        assert_eq!(parse_range_token("10..5"), Some((5.0, 10.0, false)));
        assert_eq!(parse_range_token("0.5~2"), Some((0.5, 2.0, true)));
        assert_eq!(parse_range_token("3 to 9"), Some((3.0, 9.0, false)));
        assert_eq!(parse_range_token("-5--1"), Some((-5.0, -1.0, false)));
        assert_eq!(parse_range_token("abc"), None);
        assert_eq!(parse_range_token("5"), None);
        assert_eq!(parse_range_token("1-2-3"), None);
    }

    #[test]
    fn query_dispatch() {
        let s = defaults();
        let h = Hints::default();
        assert!(matches!(parse_request("", "", &h, &s, 0), Parsed::Catalog));
        match parse_request("", "pa", &h, &s, 0) {
            Parsed::Commands { matches } => assert_eq!(matches.len(), 2),
            _ => panic!("expected commands"),
        }
        assert!(matches!(parse_request("", "zzz", &h, &s, 0), Parsed::Unknown { .. }));
        let r = request("", "10");
        assert_eq!((r.format, r.count, r.count_specified), (Format::Number, 10, true));
        let r = request("", "uuid 3 nodash");
        assert_eq!((r.format, r.count, r.uuid_style), (Format::Uuid, 3, UuidStyle::NoDash));
        let r = request("number", "5 1-6");
        assert_eq!((r.count, r.min, r.max), (5, 1.0, 6.0));
        let r = request("number", "");
        assert!(!r.count_specified);
    }

    #[test]
    fn hints_override_arguments() {
        let hints = Hints { count: "7".into(), range: "2.5-9".into(), length: "".into() };
        match parse_request("number", "", &hints, &defaults(), 0) {
            Parsed::Generate(r) => assert_eq!((r.count, r.min, r.max, r.is_float), (7, 2.5, 9.0, true)),
            _ => panic!(),
        }
        let hints = Hints { count: "".into(), range: "".into(), length: "32".into() };
        match parse_request("password", "", &hints, &defaults(), 0) {
            Parsed::Generate(r) => assert_eq!(r.length, 32),
            _ => panic!(),
        }
    }

    #[test]
    fn password_and_hex_arguments() {
        let r = request("password", "3 24 digits");
        assert_eq!((r.count, r.length, r.charset.as_str()), (3, 24, "digits"));
        let r = request("hex", "1 500");
        assert_eq!(r.length, MAX_HEX_LENGTH);
        let mut rng = Rng::with_seed(7);
        let v = generate_one(&request("hex", "1 20"), &mut rng);
        assert_eq!(v.len(), 20);
        assert!(v.chars().all(|c| c.is_ascii_hexdigit()));
        let p = generate_one(&request("password", "1 30 digits"), &mut rng);
        assert_eq!(p.len(), 30);
        assert!(p.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn number_generation_respects_range_and_float_flag() {
        let mut rng = Rng::with_seed(1);
        let r = request("number", "20 5-8");
        for v in generate_values(&r, &mut rng) {
            let n: i64 = v.parse().unwrap();
            assert!((5..=8).contains(&n));
        }
        let r = request("number", "20 0-1 float");
        assert!(r.is_float);
        for v in generate_values(&r, &mut rng) {
            let n: f64 = v.parse().unwrap();
            assert!((0.0..=1.0).contains(&n));
        }
        assert!(!request("number", "1 4-4 float").is_float);
    }

    #[test]
    fn uuid_formats() {
        let mut rng = Rng::with_seed(3);
        let u = rng.uuid();
        assert_eq!(u.len(), 36);
        assert_eq!(&u[14..15], "4");
        assert!(matches!(&u[19..20], "8" | "9" | "a" | "b"));
        assert_eq!(format_uuid(&u, UuidStyle::NoDash).len(), 32);
        assert!(format_uuid(&u, UuidStyle::Braces).starts_with('{'));
        assert!(format_uuid(&u, UuidStyle::Urn).starts_with("urn:uuid:"));
    }

    #[test]
    fn date_helpers() {
        assert_eq!(parse_date_token("2000-01-01"), Some(DEFAULT_DATE_START_MS));
        assert_eq!(parse_date_token("2024"), Some(1_704_067_200_000));
        assert_eq!(parse_date_token("2023-02-30"), None);
        assert_eq!(parse_date_token("2024-02-29"), Some(1_709_164_800_000));
        assert_eq!(parse_date_token("24-01-01"), None);
        assert_eq!(format_date_value(1_709_164_800_000, DateFormat::Iso), "2024-02-29");
        assert_eq!(format_date_value(1_709_164_861_000, DateFormat::Datetime), "2024-02-29 00:01:01");
        assert_eq!(format_date_value(1_709_164_861_999, DateFormat::Unix), "1709164861");
        assert_eq!(format_date_value(-86_400_000, DateFormat::Iso), "1969-12-31");
    }

    #[test]
    fn date_arguments_and_generation() {
        let r = request("date", "datetime 2020-01-01 2020-01-31");
        assert_eq!(r.date_format, DateFormat::Datetime);
        let r = request("date", "unix 2021-06-01/2021-05-01");
        assert_eq!(r.date_format, DateFormat::Unix);
        assert!(r.start_ms < r.end_ms);
        let mut rng = Rng::with_seed(9);
        let r = request("date", "5 2020-01-01:2020-01-31");
        for v in generate_values(&r, &mut rng) {
            assert!(v.as_str() >= "2020-01-01" && v.as_str() <= "2020-01-31");
        }
    }

    #[test]
    fn misc_generators_have_expected_shape() {
        let mut rng = Rng::with_seed(11);
        let e = generate_one(&request("email", ""), &mut rng);
        assert!(e.contains('@') && e.contains('.'));
        assert!(e.chars().all(|c| c.is_ascii()));
        let c = generate_one(&request("color", ""), &mut rng);
        assert_eq!(c.len(), 7);
        assert!(c.starts_with('#'));
        assert_eq!(generate_one(&request("mac", ""), &mut rng).split(':').count(), 6);
        assert_eq!(generate_one(&request("ip", "v6"), &mut rng).split(':').count(), 8);
        assert_eq!(generate_one(&request("ip", ""), &mut rng).split('.').count(), 4);
        assert!(generate_one(&request("phone", ""), &mut rng).starts_with("+1 "));
        assert!(generate_one(&request("url", ""), &mut rng).starts_with("https://"));
        assert!(matches!(generate_one(&request("bool", ""), &mut rng).as_str(), "true" | "false"));
        assert!(generate_one(&request("country", ""), &mut rng).ends_with(')'));
        assert_eq!(generate_one(&request("words", ""), &mut rng).split(' ').count(), 1);
        let s = generate_one(&request("lorem", ""), &mut rng);
        assert!(s.ends_with('.') && s.chars().next().unwrap().is_uppercase());
        let p = generate_one(&request("paragraph", ""), &mut rng);
        assert!(p.matches('.').count() >= 3);
        assert_eq!(request("name", "first").name_style, NameStyle::First);
        assert!(request("ip", "ipv6").ipv6);
        assert_eq!(request("lorem", "words").lorem_unit, LoremUnit::Words);
    }

    #[test]
    fn joins_values() {
        let one = toks(&["a\"b"]);
        let many = toks(&["x", "y"]);
        assert_eq!(join_values(&one, JoinStyle::Json), "\"a\\\"b\"");
        assert_eq!(join_values(&many, JoinStyle::Json), "[\"x\",\"y\"]");
        assert_eq!(join_values(&many, JoinStyle::Csv), "x, y");
        assert_eq!(join_values(&many, JoinStyle::Newline), "x\ny");
    }

    #[test]
    fn rng_int_handles_bounds() {
        let mut rng = Rng::with_seed(5);
        for _ in 0..200 {
            let v = rng.int(5, -5);
            assert!((-5..=5).contains(&v));
        }
        assert_eq!(rng.int(4, 4), 4);
        let _ = rng.int(i64::MIN, i64::MAX);
    }

    #[test]
    fn tool_generates_and_validates() {
        let mut rng = Rng::with_seed(2);
        let args = serde_json::json!({"format": "pwd", "count": 3, "length": 10})
            .as_object()
            .unwrap()
            .clone();
        let (format, values) = run_generate_tool(&args, &defaults(), 0, &mut rng).unwrap();
        assert_eq!(format, Format::Password);
        assert_eq!(values.len(), 3);
        assert!(values.iter().all(|v| v.len() == 10));

        let args = serde_json::json!({"format": "number", "min": 7, "max": 7, "count": 2})
            .as_object()
            .unwrap()
            .clone();
        let (_, values) = run_generate_tool(&args, &defaults(), 0, &mut rng).unwrap();
        assert_eq!(values, vec!["7", "7"]);

        let args = serde_json::json!({"format": "bogus"}).as_object().unwrap().clone();
        assert_eq!(run_generate_tool(&args, &defaults(), 0, &mut rng).unwrap_err(), "Unknown format: bogus");
        let args = serde_json::Map::new();
        assert_eq!(run_generate_tool(&args, &defaults(), 0, &mut rng).unwrap_err(), "Unknown format: ");
    }

    #[test]
    fn plugin_json_tool_matches_handler() {
        let manifest: serde_json::Value = serde_json::from_str(include_str!("../plugin.json")).unwrap();
        assert_eq!(manifest["PluginTools"][0]["Handler"], TOOL_GENERATE);
        let formats = manifest["PluginTools"][0]["InputSchema"]["properties"]["format"]["enum"].as_array().unwrap();
        assert_eq!(formats.len(), FORMATS.len());
        for f in formats {
            assert!(resolve_format(f.as_str().unwrap()).is_some());
        }
        assert_eq!(manifest["Commands"].as_array().unwrap().len(), 18);
        assert_eq!(manifest["SettingDefinitions"].as_array().unwrap().len(), 6);
    }
}
