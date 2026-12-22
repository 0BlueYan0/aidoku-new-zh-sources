//! API lines the reader can choose in the settings.
//!
//! The site publishes the lines of its own app in an encrypted file (`net::fetch_lines`).
//! `jm3_Server` holds `[domain, name]` pairs, `線路1` to `線路5` on 2026-12-22. The choice is
//! stored by name because the domains behind the names change.

use aidoku::{
	alloc::{String, Vec, format},
	imports::defaults::{DefaultValue, defaults_get, defaults_get_json, defaults_set},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const LINE_KEY: &str = "line";
pub const CUSTOM_KEY: &str = "customBaseUrl";
pub const AUTO: &str = "auto";
const LINES_KEY: &str = "knownLines";

/// The site's list on 2026-12-22, used until a fetch has worked once.
const BUILT_IN: [(&str, &str); 5] = [
	("線路1", "www.cdnutc.club"),
	("線路2", "www.cdnutc.cc"),
	("線路3", "www.cdngwc.net"),
	("線路4", "www.cdngwc.club"),
	("線路5", "www.cdnbtd.me"),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
	pub name: String,
	pub domain: String,
}

/// What the reader set up. `net::ApiContext` keeps the choice it was built for, so a change
/// in the settings is noticed on the next call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
	Auto,
	Line(String),
	/// The reader's own API domain. It is never replaced by one of the site's lines.
	Custom(String),
}

/// Reads defaults only, never the network.
pub fn choice() -> Choice {
	make_choice(
		defaults_get::<String>(CUSTOM_KEY).as_deref(),
		defaults_get::<String>(LINE_KEY).as_deref(),
	)
}

fn make_choice(custom: Option<&str>, line: Option<&str>) -> Choice {
	if let Some(domain) = custom.and_then(normalize_domain) {
		return Choice::Custom(domain);
	}
	match line {
		Some(name) if !name.is_empty() && name != AUTO => Choice::Line(name.into()),
		_ => Choice::Auto,
	}
}

/// Reduces a domain or a URL to its host name; `None` when it is not a host name.
pub fn normalize_domain(value: &str) -> Option<String> {
	let value = value.trim();
	let rest = value.split_once("://").map_or(value, |(_, rest)| rest);
	let host = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
	let valid = host.contains('.')
		&& host.split('.').all(|label| {
			!label.is_empty()
				&& !label.starts_with('-')
				&& !label.ends_with('-')
				&& label
					.bytes()
					.all(|b| b.is_ascii_alphanumeric() || b == b'-')
		});
	valid.then_some(host)
}

/// Lines in the site's decrypted list: `jm3_Server`, or the bare domains of `Server` named
/// by their position when it has no usable pair.
pub fn parse_lines(json: &[u8]) -> Option<Vec<Line>> {
	let root: Value = serde_json::from_slice(json).ok()?;
	let named = root["jm3_Server"].as_array().into_iter().flatten();
	let mut lines: Vec<Line> = Vec::new();
	for pair in named {
		if let (Some(domain), Some(name)) = (pair[0].as_str(), pair[1].as_str()) {
			push_line(&mut lines, name.trim().into(), domain);
		}
	}
	if lines.is_empty() {
		for domain in root["Server"].as_array().into_iter().flatten() {
			let name = format!("線路{}", lines.len() + 1);
			push_line(&mut lines, name, domain.as_str().unwrap_or_default());
		}
	}
	(!lines.is_empty()).then_some(lines)
}

fn push_line(lines: &mut Vec<Line>, name: String, domain: &str) {
	if let Some(domain) = normalize_domain(domain)
		&& !name.is_empty()
		&& !lines
			.iter()
			.any(|line| line.domain == domain || line.name == name)
	{
		lines.push(Line { name, domain });
	}
}

/// Stores a fetched list. When the fetch failed, answers with the stored list, or with the
/// built-in one when nothing was stored. Never empty.
pub fn remember(fetched: Option<Vec<Line>>) -> Vec<Line> {
	if let Some(lines) = fetched {
		if let Ok(json) = serde_json::to_string(&lines) {
			defaults_set(LINES_KEY, DefaultValue::String(json));
		}
		return lines;
	}
	defaults_get_json::<Vec<Line>>(LINES_KEY)
		.ok()
		.filter(|lines| !lines.is_empty())
		.unwrap_or_else(|| {
			BUILT_IN
				.iter()
				.map(|(name, domain)| Line {
					name: (*name).into(),
					domain: (*domain).into(),
				})
				.collect()
		})
}

/// Domains in the order they are tried: the chosen line first, the others after it in list
/// order. A chosen name that is no longer on the list counts as automatic. After a failure
/// the order starts behind the domain that failed.
pub fn candidates(lines: Vec<Line>, choice: &Choice, failed: Option<&str>) -> Vec<String> {
	if let Choice::Custom(domain) = choice {
		return [domain.clone()].into();
	}
	let chosen = match choice {
		Choice::Line(name) => lines.iter().position(|line| line.name == *name),
		_ => None,
	};
	let mut domains: Vec<String> = lines.into_iter().map(|line| line.domain).collect();
	if let Some(i) = chosen {
		domains[..=i].rotate_right(1);
	}
	if let Some(i) = failed.and_then(|failed| domains.iter().position(|domain| domain == failed)) {
		domains.rotate_left(i + 1);
	}
	domains
}

#[cfg(test)]
mod test {
	use super::*;
	use aidoku_test::aidoku_test;

	fn built_in() -> Vec<Line> {
		// `DefaultValue::Null` leaves the old value in the test runner
		defaults_set(LINES_KEY, DefaultValue::String(String::new()));
		remember(None)
	}

	#[aidoku_test]
	fn domains_are_reduced_to_the_host() {
		for value in [
			"www.cdnutc.club",
			" https://WWW.cdnutc.club/ ",
			"http://www.cdnutc.club/setting?a=1",
		] {
			assert_eq!(normalize_domain(value).as_deref(), Some("www.cdnutc.club"));
		}
		for value in ["", "localhost", "a..com", "-a.com", "a b.com", "user@a.com"] {
			assert_eq!(normalize_domain(value), None);
		}
	}

	#[aidoku_test]
	fn own_domain_wins_and_a_bad_one_is_ignored() {
		assert_eq!(make_choice(None, None), Choice::Auto);
		assert_eq!(make_choice(Some(""), Some("auto")), Choice::Auto);
		assert_eq!(
			make_choice(Some("nonsense"), Some("線路3")),
			Choice::Line("線路3".into())
		);
		assert_eq!(
			make_choice(Some("https://a.com/"), Some("線路3")),
			Choice::Custom("a.com".into())
		);
	}

	#[aidoku_test]
	fn plain_server_list_is_the_fallback() {
		for json in [
			r#"{"Server":["a.com","a.com","b.com"]}"#,
			r#"{"Server":["a.com","b.com"],"jm3_Server":[]}"#,
			r#"{"Server":["a.com",7,"b.com"],"jm3_Server":"changed"}"#,
		] {
			let lines = parse_lines(json.as_bytes()).unwrap();
			let found: Vec<_> = lines
				.iter()
				.map(|line| (line.name.as_str(), line.domain.as_str()))
				.collect();
			assert_eq!(found, [("線路1", "a.com"), ("線路2", "b.com")]);
		}
		assert_eq!(parse_lines(b"{}"), None);
		assert_eq!(parse_lines(b"<html>"), None);
	}

	#[aidoku_test]
	fn chosen_line_is_first_and_the_rest_keep_their_order() {
		let order = |choice: &Choice, failed| candidates(built_in(), choice, failed);
		let auto = order(&Choice::Auto, None);
		assert_eq!(auto[0], "www.cdnutc.club");
		assert_eq!(auto.len(), 5);
		let third = Choice::Line("線路3".into());
		assert_eq!(
			order(&third, None),
			[
				"www.cdngwc.net",
				"www.cdnutc.club",
				"www.cdnutc.cc",
				"www.cdngwc.club",
				"www.cdnbtd.me"
			]
		);
		// The chosen line failed: the next request starts with another, the chosen one is last.
		let after = order(&third, Some("www.cdngwc.net"));
		assert_eq!(after[0], "www.cdnutc.club");
		assert_eq!(after[4], "www.cdngwc.net");
		assert_eq!(order(&Choice::Line("線路9".into()), None), auto);
	}

	#[aidoku_test]
	fn own_domain_is_never_replaced() {
		let own = Choice::Custom("a.com".into());
		assert_eq!(candidates(built_in(), &own, None), ["a.com"]);
		assert_eq!(candidates(Vec::new(), &own, Some("a.com")), ["a.com"]);
	}

	#[aidoku_test]
	fn fetched_list_is_kept_for_the_next_failure() {
		let fetched: Vec<Line> = parse_lines(br#"{"jm3_Server":[["new.com","L1"]]}"#).unwrap();
		assert_eq!(remember(Some(fetched.clone())), fetched);
		assert_eq!(remember(None), fetched);
		assert_eq!(built_in().len(), 5);
	}
}

#[cfg(all(test, feature = "fixtures"))]
#[rustfmt::skip]
#[path = "fixture_tests/lines.rs"]
mod fixture_tests;
