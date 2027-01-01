//! Vietnamese stock prices as SSI FastConnect V3 tells them: <https://developers.ssi.com.vn>.
use serde_json::Value;

/// How many symbols are asked for. Each is a request of its own, and the service limits those.
pub const MOST: usize = 30;
/// Fewer shares than this on a day make a price move say little.
pub const THIN: u64 = 10_000;

/// The last session of one symbol that there is anything about.
#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub symbol: String,
    /// As the service writes it.
    pub price: f64,
    pub change: f64,
    /// In percent.
    pub percent: f64,
    /// Shares matched on that day.
    pub volume: u64,
    /// `2026-12-31`.
    pub day: String,
    /// Left over from an earlier round: the last one brought nothing newer.
    pub held: bool,
}

/// Whether this can be a symbol. It goes into an address as it is.
pub fn symbol(s: &str) -> Option<String> {
    let s = s.trim().to_ascii_uppercase();
    (!s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(s)
}

/// Adds what was typed, one symbol or several apart by spaces or commas. What cannot be a symbol or is too much
/// comes back, so that it can be said.
pub fn add(list: &mut Vec<String>, typed: &str) -> Vec<String> {
    let mut left = vec![];
    for word in typed.split([' ', ',', ';', '\n', '\t', '\r']).filter(|w| !w.is_empty()) {
        match symbol(word) {
            Some(s) if list.iter().any(|x| symbol(x).as_deref() == Some(&s)) => {}
            Some(s) if list.len() < MOST => list.push(s),
            _ => left.push(word.to_string()),
        }
    }
    left
}

/// The key and the secret, one on each of the first two lines that say anything. `#` starts a remark.
pub fn credentials(text: &str) -> Option<(String, String)> {
    let mut lines = text.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    // A file in another encoding would otherwise pass for a strange key, and be sealed like that.
    let plain = |l: &str| l.bytes().all(|b| b.is_ascii_graphic()).then(|| l.to_string());
    Some((plain(lines.next()?)?, plain(lines.next()?)?))
}

/// The text of the key file. Windows PowerShell writes UTF-16 unless told otherwise.
pub fn decode(bytes: &[u8]) -> String {
    match bytes.strip_prefix(&[0xff, 0xfe]) {
        Some(b) => String::from_utf16_lossy(&b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>()),
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// How many milliseconds until prices are worth asking for again, at this second in UTC. The exchanges of Vietnam,
/// seven hours ahead, trade on weekdays from 9:00 to 15:00.
pub fn wait(utc: i64) -> u32 {
    const OPEN: i64 = 9 * 3600;
    const SHUT: i64 = 15 * 3600 + 5 * 60;
    const SELDOM: i64 = 30 * 60;
    let there = utc + 7 * 3600;
    let (day, second) = (there.div_euclid(86_400), there.rem_euclid(86_400));
    let weekday = (day + 3).rem_euclid(7) < 5;
    let seconds = match second {
        s if weekday && (OPEN..SHUT).contains(&s) => 60,
        s if weekday && s < OPEN => (OPEN - s).min(SELDOM),
        _ => SELDOM,
    };
    seconds as u32 * 1000
}

/// The access token and the UTC second until which it holds.
pub fn token(json: &str) -> Option<(String, i64)> {
    let v: Value = serde_json::from_str(json).ok()?;
    let token = v.get("accessToken")?.as_str()?;
    // It goes into a header, so it must not be able to start another one.
    let plain = !token.is_empty() && token.bytes().all(|b| b.is_ascii_graphic());
    plain.then(|| (token.to_string(), v.get("expiresAt").and_then(Value::as_i64).unwrap_or(0)))
}

/// The newest day of a `securitiesSummary` answer.
pub fn summary(json: &str, symbol: &str) -> Option<Quote> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |d: &Value, k: &str| d.get(k).and_then(Value::as_str).map(str::to_string);
    let number = |d: &Value, k: &str| d.get(k).and_then(|x| x.as_f64().or_else(|| x.as_str()?.parse().ok())).filter(|n: &f64| n.is_finite());
    let of = |d: &Value| text(d, "symbol").is_some_and(|s| s.eq_ignore_ascii_case(symbol));
    let last = v.get("data")?.as_array()?.iter().filter(|d| of(d)).max_by_key(|d| text(d, "tradingDate"))?;
    Some(Quote {
        symbol: symbol.to_string(),
        price: number(last, "close")?,
        change: number(last, "priceChange").unwrap_or(0.0),
        percent: number(last, "priceChangePercentage").unwrap_or(0.0),
        volume: number(last, "totalMatch").map_or(0, |n| n.max(0.0) as u64),
        day: text(last, "tradingDate").unwrap_or_default(),
        held: false,
    })
}

/// The symbols for the bar, which has little room: those that moved most, of the ones with real trade behind them.
pub fn movers(all: &[Quote], most: usize) -> Vec<&Quote> {
    let mut v: Vec<&Quote> = all.iter().collect();
    // A stable sort: among equals the order of the list stays.
    v.sort_by(|a, b| (b.volume >= THIN).cmp(&(a.volume >= THIN)).then(b.percent.abs().total_cmp(&a.percent.abs())));
    v.truncate(most);
    v
}

/// The newest quotes in the order of the list. A symbol that brought none this time keeps the one it had.
pub fn merge(symbols: &[String], old: &[Quote], new: Vec<Quote>) -> Vec<Quote> {
    let one = |s: String| new.iter().find(|q| q.symbol == s).cloned().or_else(|| old.iter().find(|q| q.symbol == s).map(|q| Quote { held: true, ..q.clone() }));
    symbols.iter().filter_map(|s| symbol(s)).filter_map(one).collect()
}

/// `16,950` or `45.50`: thousands apart, and no more decimals than there are.
pub fn price(p: f64) -> String {
    let decimals = if p.fract() == 0.0 { 0 } else { 2 };
    let all = format!("{p:.decimals$}");
    let (whole, rest) = all.split_once('.').map_or((all.as_str(), None), |(w, r)| (w, Some(r)));
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && c.is_ascii_digit() && (whole.len() - i) % 3 == 0 && out.ends_with(|c: char| c.is_ascii_digit()) {
            out.push(',');
        }
        out.push(c);
    }
    rest.map_or(out.clone(), |r| format!("{out}.{r}"))
}

/// `16.9M`, `450K`, `900`.
pub fn volume(v: u64) -> String {
    match v {
        1_000_000.. => format!("{:.1}M", v as f64 / 1e6),
        1_000.. => format!("{}K", v / 1000),
        _ => v.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_day_of_the_asked_symbol_is_taken() {
        // The shape of the answer as in the quick start of the service.
        let json = r#"{"data":[
            {"symbol":"SSI","tradingDate":"2026-05-19","close":"44.50","totalMatch":"1"},
            {"symbol":"SSI","tradingDate":"2026-05-20","priceChange":"1.00","priceChangePercentage":"2.25","close":"45.50","totalMatch":"1250000"},
            {"symbol":"VNM","tradingDate":"2026-05-21","close":"1"}]}"#;
        let q = summary(json, "SSI").unwrap();
        assert_eq!((q.price, q.change, q.percent, q.volume, q.day.as_str()), (45.5, 1.0, 2.25, 1_250_000, "2026-05-20"));
        assert_eq!(summary(json, "VIC"), None);
        assert_eq!(summary("{}", "SSI"), None);
    }
    #[test]
    fn several_symbols_are_added_once_each() {
        let mut list = vec!["VNM".to_string()];
        assert_eq!(add(&mut list, "vic, vnm  gas;A&B"), ["A&B"]);
        assert_eq!(list, ["VNM", "VIC", "GAS"]);
        let mut full: Vec<String> = (0..MOST).map(|n| format!("S{n}")).collect();
        assert_eq!(add(&mut full, "NEW"), ["NEW"]);
    }
    #[test]
    fn nothing_but_letters_and_digits_goes_into_an_address() {
        assert_eq!(symbol(" vnm "), Some("VNM".into()));
        assert_eq!(symbol("A&b=1"), None);
        assert_eq!(symbol(""), None);
    }
    #[test]
    fn a_token_with_a_line_break_is_none() {
        assert_eq!(token(r#"{"accessToken":"abc.def","expiresAt":5}"#), Some(("abc.def".into(), 5)));
        assert_eq!(token("{\"accessToken\":\"a\\r\\nb\"}"), None);
        assert_eq!(credentials("# mine\n\nkey\n secret \n"), Some(("key".into(), "secret".into())));
        assert_eq!(credentials("only-one\n"), None);
    }
    #[test]
    fn the_bar_takes_the_movers_and_a_failed_one_keeps_its_price() {
        let q = |s: &str, percent, volume| Quote { symbol: s.into(), price: 1.0, change: 0.0, percent, volume, day: String::new(), held: false };
        let all = [q("AAA", 1.0, 50_000), q("BBB", -13.9, 100), q("CCC", -3.0, 50_000), q("DDD", 2.0, 50_000)];
        assert_eq!(movers(&all, 2).iter().map(|q| q.symbol.as_str()).collect::<Vec<_>>(), ["CCC", "DDD"]);
        assert_eq!(movers(&all, 9).len(), 4);
        let list = ["ccc".to_string(), "AAA".into(), "NEW".into()];
        let merged = merge(&list, &all, vec![q("AAA", 5.0, 1)]);
        assert_eq!(merged.iter().map(|q| (q.symbol.as_str(), q.percent)).collect::<Vec<_>>(), [("CCC", -3.0), ("AAA", 5.0)]);
    }
    #[test]
    fn it_asks_every_minute_only_while_vietnam_trades_and_is_there_at_the_opening() {
        // Monday 2026-01-05, 00:00 UTC is 07:00 in Vietnam.
        let monday = 1_767_571_200;
        let at = |hour: i64, minute: i64| wait(monday + (hour - 7) * 3600 + minute * 60) / 1000;
        assert_eq!([at(8, 0), at(8, 59), at(9, 0), at(15, 4), at(15, 5)], [1800, 60, 60, 60, 1800]);
        assert_eq!(wait(monday + 5 * 86_400 + 3 * 3600) / 1000, 1800, "Saturday");
    }
    #[test]
    fn a_key_file_written_by_powershell_is_read() {
        let utf16: Vec<u8> = [0xff, 0xfe].into_iter().chain("key\r\nsecret\r\n".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert_eq!(credentials(&decode(&utf16)), Some(("key".into(), "secret".into())));
        assert_eq!(credentials("k\0e\0y\0\nsecret"), None);
    }
    #[test]
    fn numbers_are_short_enough_for_the_bar() {
        assert_eq!([price(16950.0), price(45.5), price(900.0), price(1_234_567.0)], ["16,950", "45.50", "900", "1,234,567"]);
        assert_eq!([volume(16_863_600), volume(450_900), volume(12)], ["16.9M", "450K", "12"]);
    }
}
