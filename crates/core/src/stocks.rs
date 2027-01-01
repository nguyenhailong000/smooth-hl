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
    Some((lines.next()?.into(), lines.next()?.into()))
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
    symbols.iter().filter_map(|s| symbol(s)).filter_map(|s| new.iter().chain(old).find(|q| q.symbol == s).cloned()).collect()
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
        assert_eq!(summary(json, "FPT"), None);
        assert_eq!(summary("{}", "SSI"), None);
    }
    #[test]
    fn several_symbols_are_added_once_each() {
        let mut list = vec!["FPT".to_string()];
        assert_eq!(add(&mut list, "hpg, fpt  mwg;A&B"), ["A&B"]);
        assert_eq!(list, ["FPT", "HPG", "MWG"]);
        let mut full: Vec<String> = (0..MOST).map(|n| format!("S{n}")).collect();
        assert_eq!(add(&mut full, "NEW"), ["NEW"]);
    }
    #[test]
    fn nothing_but_letters_and_digits_goes_into_an_address() {
        assert_eq!(symbol(" fpt "), Some("FPT".into()));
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
        let q = |s: &str, percent, volume| Quote { symbol: s.into(), price: 1.0, change: 0.0, percent, volume, day: String::new() };
        let all = [q("AAA", 1.0, 50_000), q("BBB", -13.9, 100), q("CCC", -3.0, 50_000), q("DDD", 2.0, 50_000)];
        assert_eq!(movers(&all, 2).iter().map(|q| q.symbol.as_str()).collect::<Vec<_>>(), ["CCC", "DDD"]);
        assert_eq!(movers(&all, 9).len(), 4);
        let list = ["ccc".to_string(), "AAA".into(), "NEW".into()];
        let merged = merge(&list, &all, vec![q("AAA", 5.0, 1)]);
        assert_eq!(merged.iter().map(|q| (q.symbol.as_str(), q.percent)).collect::<Vec<_>>(), [("CCC", -3.0), ("AAA", 5.0)]);
    }
    #[test]
    fn numbers_are_short_enough_for_the_bar() {
        assert_eq!([price(16950.0), price(45.5), price(900.0), price(1_234_567.0)], ["16,950", "45.50", "900", "1,234,567"]);
        assert_eq!([volume(16_863_600), volume(450_900), volume(12)], ["16.9M", "450K", "12"]);
    }
}
