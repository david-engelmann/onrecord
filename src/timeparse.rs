//! ISO 8601 timestamp parsing matching Python's `datetime.fromisoformat`
//! after `Z` replacement. Calendar and ISO week dates in extended and basic
//! forms, reduced times, fractional seconds, and signed offsets under a day.

/// Parse an ISO 8601 timestamp and return microseconds since the Unix epoch (UTC), or `None`.
pub fn parse_timestamp(value: &str) -> Option<i128> {
    let replaced = value.replace('Z', "+00:00");
    parse_iso(&replaced)
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.pos + ahead).copied()
    }

    fn at_end(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn digits(&mut self, count: usize) -> Option<i64> {
        let mut value: i64 = 0;
        for _ in 0..count {
            let byte = self.peek()?;
            if !byte.is_ascii_digit() {
                return None;
            }
            value = value * 10 + (byte - b'0') as i64;
            self.pos += 1;
        }
        Some(value)
    }

    fn two_digits_here(&self) -> bool {
        matches!(self.peek(), Some(b) if b.is_ascii_digit())
            && matches!(self.peek_at(1), Some(b) if b.is_ascii_digit())
    }
}

fn fraction_micros(digits: &[u8]) -> i64 {
    let mut value: i64 = 0;
    let mut places = 0;
    for byte in digits.iter().take(6) {
        value = value * 10 + (byte - b'0') as i64;
        places += 1;
    }
    while places < 6 {
        value *= 10;
        places += 1;
    }
    value
}

fn parse_iso(text: &str) -> Option<i128> {
    let mut cursor = Cursor {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let days = date(&mut cursor)?;
    let mut micros = days.checked_mul(86_400_000_000)?;
    if cursor.at_end() {
        return Some(micros);
    }
    let separator = text[cursor.pos..].chars().next()?;
    cursor.pos += separator.len_utf8();
    let (hour, minute, second, fraction, offset) = time(&mut cursor)?;
    micros += (hour * 3600 + minute * 60 + second) as i128 * 1_000_000;
    micros += fraction as i128;
    micros -= offset;
    Some(micros)
}

fn date(cursor: &mut Cursor) -> Option<i128> {
    let year = cursor.digits(4)?;
    if year < 1 {
        return None;
    }
    if cursor.peek() == Some(b'W') {
        cursor.pos += 1;
        return week_date(cursor, year, false);
    }
    if cursor.peek() == Some(b'-') && cursor.peek_at(1) == Some(b'W') {
        cursor.pos += 2;
        return week_date(cursor, year, true);
    }
    let (month, day);
    if cursor.peek() == Some(b'-') {
        cursor.pos += 1;
        month = cursor.digits(2)?;
        if cursor.peek() != Some(b'-') {
            return None;
        }
        cursor.pos += 1;
        day = cursor.digits(2)?;
    } else if matches!(cursor.peek(), Some(b) if b.is_ascii_digit()) {
        month = cursor.digits(2)?;
        day = cursor.digits(2)?;
    } else {
        return None;
    }
    if !(1..=12).contains(&month) {
        return None;
    }
    let days_in_month = [
        31,
        if is_leap(year) { 29 } else { 28 },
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
    ][(month - 1) as usize];
    if day < 1 || day > days_in_month {
        return None;
    }
    Some(days_from_civil(year, month, day) as i128)
}

fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn week_date(cursor: &mut Cursor, year: i64, extended: bool) -> Option<i128> {
    let week = cursor.digits(2)?;
    if week < 1 || week > iso_weeks_in_year(year) {
        return None;
    }
    let mut day: i64 = 1;
    if extended {
        let day_ahead = cursor.peek() == Some(b'-')
            && matches!(cursor.peek_at(1), Some(b) if (b'1'..=b'7').contains(&b))
            && !matches!(cursor.peek_at(2), Some(b) if b.is_ascii_digit());
        if day_ahead {
            cursor.pos += 1;
            day = cursor.digits(1)?;
        }
    } else if matches!(cursor.peek(), Some(b) if b.is_ascii_digit()) {
        day = cursor.digits(1)?;
        if !(1..=7).contains(&day) {
            return None;
        }
    }
    let jan4 = days_from_civil(year, 1, 4);
    let jan4_weekday = (jan4 + 3).rem_euclid(7);
    let week_one_monday = jan4 - jan4_weekday;
    Some((week_one_monday + (week - 1) * 7 + (day - 1)) as i128)
}

fn iso_weeks_in_year(year: i64) -> i64 {
    let jan1 = days_from_civil(year, 1, 1);
    let weekday = (jan1 + 3).rem_euclid(7);
    if weekday == 3 || (weekday == 2 && is_leap(year)) {
        53
    } else {
        52
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    None,
    Extended,
    Basic,
}

fn time(cursor: &mut Cursor) -> Option<(i64, i64, i64, i64, i128)> {
    let hour = cursor.digits(2)?;
    if hour > 23 {
        return None;
    }
    let mut minute = 0i64;
    let mut second = 0i64;
    let mut mode = Mode::None;
    if colon_before_sign(cursor) {
        cursor.pos += 1;
        mode = Mode::Extended;
    } else if cursor.peek() == Some(b':') {
        cursor.pos += 1;
        mode = Mode::Extended;
        minute = cursor.digits(2)?;
        if minute > 59 {
            return None;
        }
    } else if cursor.two_digits_here() {
        mode = Mode::Basic;
        minute = cursor.digits(2)?;
        if minute > 59 {
            return None;
        }
    }
    let mut seconds_read = false;
    if mode == Mode::Extended && colon_before_sign(cursor) {
        cursor.pos += 1;
    } else if mode == Mode::Extended && cursor.peek() == Some(b':') {
        cursor.pos += 1;
        second = cursor.digits(2)?;
        if second > 59 {
            return None;
        }
        seconds_read = true;
    } else if mode == Mode::Basic && cursor.two_digits_here() {
        second = cursor.digits(2)?;
        if second > 59 {
            return None;
        }
        seconds_read = true;
    }
    let rest = &cursor.bytes[cursor.pos..];
    let boundary = rest
        .iter()
        .position(|byte| *byte == b'+' || *byte == b'-')
        .unwrap_or(rest.len());
    let fraction = tail_fraction(&rest[..boundary], mode, seconds_read, boundary < rest.len())?;
    cursor.pos += boundary;
    let offset = offset(cursor)?;
    if !cursor.at_end() {
        return None;
    }
    Some((hour, minute, second, fraction, offset))
}

fn tail_fraction(tail: &[u8], mode: Mode, seconds_read: bool, has_offset: bool) -> Option<i64> {
    if tail.is_empty() {
        return Some(0);
    }
    if tail.len() == 1 {
        return if (has_offset && tail[0].is_ascii()) || tail[0] == 0 {
            Some(0)
        } else {
            None
        };
    }
    let first = tail[0];
    if first == b'.' || first == b',' {
        return fraction_run(&tail[1..], true, has_offset);
    }
    if first == b':' {
        if mode == Mode::Extended && seconds_read {
            return fraction_run(&tail[1..], true, has_offset);
        }
        if mode == Mode::Basic {
            return fraction_run(tail, false, has_offset);
        }
        return None;
    }
    if first.is_ascii_digit() {
        let run_len = tail.iter().take_while(|byte| byte.is_ascii_digit()).count();
        if run_len == 1 {
            return None;
        }
        if mode == Mode::Basic && seconds_read {
            return fraction_run(tail, false, has_offset);
        }
        return None;
    }
    None
}

fn fraction_run(rest: &[u8], separated: bool, has_offset: bool) -> Option<i64> {
    if rest.is_empty() {
        return if separated && has_offset {
            Some(0)
        } else {
            None
        };
    }
    let window = rest.len().min(6);
    if !rest[..window].iter().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let fraction = fraction_micros(&rest[..window]);
    if rest.len() > 6 {
        let mut end = 6;
        while end < rest.len() && rest[end].is_ascii_digit() {
            end += 1;
        }
        if end < rest.len() && !has_offset && rest[end] != 0 {
            return None;
        }
    }
    Some(fraction)
}

fn colon_before_sign(cursor: &Cursor) -> bool {
    cursor.peek() == Some(b':') && matches!(cursor.peek_at(1), Some(b'+') | Some(b'-'))
}

fn offset(cursor: &mut Cursor) -> Option<i128> {
    if cursor.at_end() {
        return Some(0);
    }
    let sign: i128 = match cursor.peek() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => return None,
    };
    cursor.pos += 1;
    let hours = cursor.digits(2)?;
    let mut minutes = 0i64;
    let mut seconds = 0i64;
    let mut mode = Mode::None;
    if cursor.peek() == Some(b':') {
        cursor.pos += 1;
        mode = Mode::Extended;
        minutes = cursor.digits(2)?;
    } else if cursor.two_digits_here() {
        mode = Mode::Basic;
        minutes = cursor.digits(2)?;
    }
    let mut seconds_read = false;
    if mode == Mode::Extended && cursor.peek() == Some(b':') {
        cursor.pos += 1;
        seconds = cursor.digits(2)?;
        seconds_read = true;
    } else if mode == Mode::Basic && cursor.two_digits_here() {
        seconds = cursor.digits(2)?;
        seconds_read = true;
    }
    let mut fraction = 0i64;
    let separated = matches!(cursor.peek(), Some(b'.') | Some(b','))
        || (cursor.peek() == Some(b':') && mode == Mode::Extended && seconds_read);
    if separated {
        cursor.pos += 1;
        let rest = &cursor.bytes[cursor.pos..];
        let run = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        if run == 0 {
            return None;
        }
        fraction = fraction_micros(&rest[..run]);
        cursor.pos += run;
        let suffix = &rest[run..];
        if !suffix.is_empty() {
            if run >= 6 && suffix[0] == 0 {
                cursor.pos = cursor.bytes.len();
            } else {
                return None;
            }
        }
    }
    let total_seconds = hours * 3600 + minutes * 60 + seconds;
    if total_seconds >= 86_400 {
        return None;
    }
    if !separated && cursor.bytes[cursor.pos..] == [0] {
        cursor.pos += 1;
    }
    if total_seconds == 0 {
        fraction = 0;
    }
    Some(sign * (total_seconds as i128 * 1_000_000 + fraction as i128))
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = if shifted >= 0 { shifted } else { shifted - 399 } / 400;
    let year_of_era = shifted - era * 400;
    let month_prime = (month + 9) % 12;
    let day_of_year = (153 * month_prime + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146097 + day_of_era - 719468
}
