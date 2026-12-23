#![no_std]

use aidoku::{
	alloc::{String, Vec},
	helpers::uri::encode_uri_component,
	imports::std::{current_date, send_partial_result},
	prelude::*,
	Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, Listing, ListingProvider, Manga,
	MangaPageResult, Page, Result, Source,
};

mod decoder;
mod helper;
mod json;

use helper::*;

struct Godamanga2Source;

impl Source for Godamanga2Source {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		if let Some(query) = query.filter(|q: &String| !q.trim().is_empty()) {
			let url = format!(
				"{}/s/{}?page={page}",
				base_url(),
				encode_uri_component(query.trim())
			);
			return Ok(parse_manga_list(fetch_html(&url)?));
		}

		let mut path = String::from("manga");
		for filter in filters {
			if let FilterValue::Select { id, value } = filter {
				if id == "genre" {
					// The site's lists are paths, which can't be combined, so there is only
					// the one select. A name with no known path gets no results rather than
					// some other list.
					match category_path(&value) {
						Some(p) => path = p,
						None => {
							return Ok(MangaPageResult {
								entries: Vec::new(),
								has_next_page: false,
							})
						}
					}
				}
			}
		}
		Ok(parse_manga_list(fetch_html(&list_url(&path, page))?))
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let mut mid = cached_mid(&manga.key);

		if needs_details {
			// The site lists works whose own page is gone, so this is an error readers do
			// meet. Nothing of the library entry is touched then.
			let url = manga_url(&manga.key);
			let (mut details, found) = parse_details(&fetch_html(&url)?, &manga.key)
				.ok_or_else(|| error!("[godamanga2] no work on {url}"))?;
			// Only the chapter endpoint carries the rating.
			details.content_rating = manga.content_rating;
			details.chapters = manga.chapters.take();
			manga = details;
			if let Some(found) = found {
				remember_mid(&manga.key, &found);
				mid = Some(found);
			}
			if needs_chapters {
				send_partial_result(&manga);
			}
		} else if needs_chapters && mid.is_none() {
			// One unreachable work must not abort a whole library refresh.
			mid = fetch_html(&manga_url(&manga.key))
				.ok()
				.and_then(|html| parse_mid(&html));
			if let Some(mid) = mid.as_deref() {
				remember_mid(&manga.key, mid);
			}
		}

		if needs_chapters {
			if let Some(mid) = mid {
				if let Some((rating, chapters)) = fetch_data(&chapters_url(&mid, current_date()))
					.ok()
					.and_then(|data: String| parse_chapters(&data, &manga.key, &mid))
				{
					manga.content_rating = rating;
					manga.chapters = Some(chapters);
				}
			}
		}

		Ok(manga)
	}

	fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let Some((mid, id)) = chapter.key.split_once('/') else {
			bail!("[godamanga2] bad chapter key {}", chapter.key);
		};
		parse_pages(&fetch_data(&chapter_info_url(mid, id))?)
	}
}

impl ListingProvider for Godamanga2Source {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		match listing.id.as_str() {
			"hots" | "dayup" | "newss" => {
				Ok(parse_manga_list(fetch_html(&list_url(&listing.id, page))?))
			}
			_ => bail!("Unknown listing: {}", listing.id),
		}
	}
}

impl DeepLinkHandler for Godamanga2Source {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		let Some((slug, reader)) = split_manga_link(&url) else {
			return Ok(None);
		};
		// `/manga/<slug>/<mid>-<n>` does not carry the chapter id the API needs, only the
		// reader page does.
		if let Some(reader) = reader {
			let page = format!("{}/{reader}", manga_url(&slug));
			if let Some(key) = reader_chapter_key(&fetch_html(&page)?) {
				return Ok(Some(DeepLinkResult::Chapter {
					manga_key: slug,
					key,
				}));
			}
		}
		Ok(Some(DeepLinkResult::Manga { key: slug }))
	}
}

register_source!(Godamanga2Source, ListingProvider, DeepLinkHandler);

#[cfg(test)]
mod test {
	use super::*;
	use aidoku_test::aidoku_test;

	#[aidoku_test]
	fn work_links_open_the_work_on_any_mirror() {
		for host in ["godamh.com", "m.bzmh.org", "example.net"] {
			assert_eq!(
				Godamanga2Source::new()
					.handle_deep_link(format!("https://{host}/manga/wuliandianfeng-pikapi/"))
					.unwrap(),
				Some(DeepLinkResult::Manga {
					key: String::from("wuliandianfeng-pikapi")
				})
			);
		}
		assert_eq!(
			Godamanga2Source::new()
				.handle_deep_link(String::from("https://godamh.com/hots/page/2"))
				.unwrap(),
			None
		);
	}
}

#[cfg(all(test, feature = "fixtures"))]
#[rustfmt::skip]
#[path = "fixture_tests/lib.rs"]
mod fixture_tests;
