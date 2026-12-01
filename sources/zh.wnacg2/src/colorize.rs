//! The site's AI colouring of black-and-white albums (added 2026-11-20).
//!
//! The site's reader (`themes/weitu/images/mtr.js`) fetches
//! `/index.php?ctl=photos&act=mcolor_result&aid=<aid>` and swaps each page for a coloured
//! WebP. The answer maps the original page path (the part after the image host, as
//! `translate::page_key` computes it) to the coloured image, so the translation boxes,
//! which are keyed the same way and given as shares of the page size, still line up.
//!
//! Only albums someone already coloured are shown. Ordering one (`mcolor_request`) spends
//! the reader's site quota, and the user chose not to do that from the app (2026-12-01).

use aidoku::{
	alloc::{String, Vec},
	imports::defaults::defaults_get,
	prelude::*,
};

use crate::helper::{base_url, json_object_entries, json_string};

/// `settings.json` key.
const ENABLED_KEY: &str = "colorize";

pub fn enabled() -> bool {
	defaults_get::<bool>(ENABLED_KEY).unwrap_or(false)
}

pub fn result_url(aid: &str) -> String {
	format!(
		"{}/index.php?ctl=photos&act=mcolor_result&aid={aid}",
		base_url()
	)
}

/// Every coloured page of an `mcolor_result` answer as (page key, coloured image URL).
///
/// An album nobody coloured answers `"pages":[]`, an unknown one `{"ok":0,…}`; both give
/// an empty list. Pages the site left in their original colours are absent from the
/// answer, and so are pages of an album still being coloured that are not done yet.
pub fn parse_result(json: &str) -> Vec<(String, String)> {
	if !json.contains("\"ok\":1") {
		return Vec::new();
	}
	json_object_entries(json, "pages")
		.into_iter()
		.filter_map(|(path, page)| {
			let url = json_string(page, "url").filter(|u| u.starts_with("http"))?;
			Some((path, url))
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	use aidoku_test::aidoku_test;

	#[aidoku_test]
	fn escaped_paths_and_urls_are_restored() {
		let json = concat!(
			r#"{"ok":1,"aid":1,"pages":{"data\/1\/0002.jpg":"#,
			r#"{"url":"https:\/\/img.example\/aicolor\/1\/0002.webp?verify=a","w":10,"h":20}}}"#
		);
		assert_eq!(
			parse_result(json),
			[(
				String::from("data/1/0002.jpg"),
				String::from("https://img.example/aicolor/1/0002.webp?verify=a")
			)]
		);
	}

	#[aidoku_test]
	fn a_page_without_url_is_left_out() {
		let json = concat!(
			r#"{"ok":1,"pages":{"data/1/0001.jpg":{"w":10,"h":20},"#,
			r#""data/1/0002.jpg":{"url":"https://img.example/2.webp"}}}"#
		);
		let pages = parse_result(json);
		assert_eq!(pages.len(), 1);
		assert_eq!(pages[0].0, "data/1/0002.jpg");
	}

	#[aidoku_test]
	fn uncoloured_and_unknown_albums_are_empty() {
		assert!(parse_result(r#"{"ok":1,"complete":0,"pages":[]}"#).is_empty());
		assert!(parse_result(r#"{"ok":0,"err":"x"}"#).is_empty());
		assert!(parse_result("").is_empty());
	}
}

#[cfg(all(test, feature = "fixtures"))]
#[rustfmt::skip]
#[path = "fixture_tests/colorize.rs"]
mod fixture_tests;
