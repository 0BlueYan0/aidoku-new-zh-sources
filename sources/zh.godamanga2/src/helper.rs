use crate::{
	decoder,
	json::{json_field, json_items, json_string},
};
use aidoku::{
	alloc::{collections::BTreeSet, String, Vec},
	imports::{
		defaults::{defaults_get, defaults_set, DefaultValue},
		html::{Document, Element},
		net::Request,
		std::parse_date,
	},
	prelude::*,
	Chapter, ContentRating, Manga, MangaPageResult, MangaStatus, Page, PageContent, Result, Viewer,
};

/// Fallback when neither `customBaseUrl` nor `url` is set. Keep it the first of `urls` in
/// `res/source.json`.
const BASE_URL: &str = "https://godamh.com";

/// The API every mirror's reader page names (2026-12-23). It answers without `Origin` or
/// `Referer`, but refuses clients whose user agent is not a browser's (curl gets a 403).
const API_URL: &str = "https://v2.apikk.top";
const USER_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) \
	AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";

/// Setting key for the image route picker in `res/settings.json`. The values are the site's:
/// `c` 主線路, `t` 備用線路.
const IMAGE_ROUTE_KEY: &str = "image_route";

/// `filters.json`'s `genre` options as (id, name), in the same order, without `全部`. The
/// site's own list and names (2026-12-23). A tapped tag arrives as its name.
pub const CATEGORIES: [(&str, &str); 36] = [
	("manga-genre/kr", "韩漫"),
	("manga-genre/hots", "热门漫画"),
	("manga-genre/cn", "国漫"),
	("manga-genre/qita", "其他"),
	("manga-genre/jp", "日漫"),
	("manga-genre/ou-mei", "欧美"),
	("manga-tag/fuchou", "复仇"),
	("manga-tag/gufeng", "古风"),
	("manga-tag/qihuan", "奇幻"),
	("manga-tag/nixi", "逆袭"),
	("manga-tag/yineng", "异能"),
	("manga-tag/zhaixiang", "宅向"),
	("manga-tag/chuanyue", "穿越"),
	("manga-tag/rexue", "热血"),
	("manga-tag/chunai", "纯爱"),
	("manga-tag/xitong", "系统"),
	("manga-tag/zhongsheng", "重生"),
	("manga-tag/maoxian", "冒险"),
	("manga-tag/lingyi", "灵异"),
	("manga-tag/danvzhu", "大女主"),
	("manga-tag/juqing", "剧情"),
	("manga-tag/lianai", "恋爱"),
	("manga-tag/xuanhuan", "玄幻"),
	("manga-tag/nvshen", "女神"),
	("manga-tag/kehuan", "科幻"),
	("manga-tag/mohuan", "魔幻"),
	("manga-tag/tuili", "推理"),
	("manga-tag/lieqi", "猎奇"),
	("manga-tag/zhiyu", "治愈"),
	("manga-tag/doushi", "都市"),
	("manga-tag/yixing", "异形"),
	("manga-tag/qingchun", "青春"),
	("manga-tag/mori", "末日"),
	("manga-tag/xuanyi", "悬疑"),
	("manga-tag/xiuxian", "修仙"),
	("manga-tag/zhandou", "战斗"),
];

// ---------------------------------------------------------------------------
// Networking
// ---------------------------------------------------------------------------

/// Resolve the base URL, most specific source first: the `customBaseUrl` text setting,
/// then the domain the app's `allowsBaseUrlSelect` picker wrote to `url`, then the
/// compiled-in default.
pub fn base_url() -> String {
	for key in ["customBaseUrl", "url"] {
		if let Some(url) = defaults_get::<String>(key)
			.as_deref()
			.and_then(normalize_base_url)
		{
			return url;
		}
	}
	String::from(BASE_URL)
}

/// Tidy a base URL typed by the user or written by the app: trim it, drop the trailing
/// slash and supply `https://` when the scheme was left out. Blank input yields `None`.
fn normalize_base_url(value: &str) -> Option<String> {
	let trimmed = value.trim().trim_end_matches('/');
	if trimmed.is_empty() {
		None
	} else if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
		Some(String::from(trimmed))
	} else {
		Some(format!("https://{trimmed}"))
	}
}

/// A non-2xx answer is an error, so an error page is never read as an empty list.
pub fn fetch_html(url: &str) -> Result<Document> {
	let response = Request::get(url)?.header("User-Agent", USER_AGENT).send()?;
	let status = response.status_code();
	if !(200..300).contains(&status) {
		bail!("[godamanga2] HTTP {status} for {url}");
	}
	Ok(response.get_html()?)
}

/// Fetch an API endpoint and return the `data` value of its `{code, data, status}` envelope.
pub fn fetch_data(url: &str) -> Result<String> {
	let base = base_url();
	let response = Request::get(url)?
		.header("User-Agent", USER_AGENT)
		.header("Origin", &base)
		.header("Referer", &format!("{base}/"))
		.send()?;
	let status = response.status_code();
	if !(200..300).contains(&status) {
		bail!("[godamanga2] HTTP {status} for {url}");
	}
	let body = response.get_string()?;
	if json_field(&body, "code") != Some("200") {
		bail!(
			"[godamanga2] {url}: code {:?} {}",
			json_field(&body, "code"),
			json_string(&body, "msg").unwrap_or_default()
		);
	}
	json_field(&body, "data")
		.map(String::from)
		.ok_or_else(|| error!("[godamanga2] {url}: no data"))
}

// ---------------------------------------------------------------------------
// URLs and keys
//
// A manga key is the slug, which every mirror shares. A chapter key is `<mid>/<chapter id>`,
// because `get_page_list` needs the work's numeric id and must not depend on the details
// having been read first.
// ---------------------------------------------------------------------------

pub fn manga_url(slug: &str) -> String {
	format!("{}/manga/{slug}", base_url())
}

pub fn list_url(path: &str, page: i32) -> String {
	format!("{}/{path}/page/{page}", base_url())
}

/// The timestamp keeps Cloudflare from answering with a stored list: the plain address may
/// be served from its cache for 30 days (`max-age=2592000`). On 2026-12-23 one of 22 works
/// came back without its newest chapter that way, and never with the timestamp.
pub fn chapters_url(mid: &str, timestamp: i64) -> String {
	format!("{API_URL}/api/manga/get?mid={mid}&mode=all&_={timestamp}")
}

pub fn chapter_info_url(mid: &str, id: &str) -> String {
	format!("{API_URL}/api/v2/chapter/getinfo?m={mid}&c={id}")
}

/// Split a `/manga/<slug>[/<reader part>]` link, on any host or without one.
pub fn split_manga_link(link: &str) -> Option<(String, Option<String>)> {
	let (_, rest) = link.split_once("/manga/")?;
	let path = rest
		.split(['?', '#'])
		.next()
		.unwrap_or(rest)
		.trim_end_matches('/');
	let (slug, reader) = match path.split_once('/') {
		Some((slug, reader)) => (slug, Some(String::from(reader))),
		None => (path, None),
	};
	// `/manga/page/2` is the list of all works.
	(!slug.is_empty() && slug != "page").then(|| (String::from(slug), reader))
}

/// A `genre` filter value: an option id as sent from the filter sheet, or a name as sent by a
/// tapped tag. Works carry tags the filter sheet does not list (`校园`), whose paths are kept
/// when their details are read. `None` for anything else.
pub fn category_path(value: &str) -> Option<String> {
	CATEGORIES
		.iter()
		.find(|(id, name)| *id == value || *name == value)
		.map(|(id, _)| String::from(*id))
		.or_else(|| {
			defaults_get::<String>(&format!("tag_{value}")).filter(|s: &String| !s.is_empty())
		})
}

fn remember(key: &str, value: &str) {
	defaults_set(key, DefaultValue::String(String::from(value)));
}

/// A work's numeric id never changes, so a chapter-only library refresh can skip the
/// details page.
pub fn remember_mid(slug: &str, mid: &str) {
	remember(&format!("mid_{slug}"), mid);
}

pub fn cached_mid(slug: &str) -> Option<String> {
	defaults_get::<String>(&format!("mid_{slug}")).filter(|s: &String| !s.is_empty())
}

// ---------------------------------------------------------------------------
// Pages of the site
// ---------------------------------------------------------------------------

fn text_of(el: &Element) -> String {
	el.text()
		.map(|t: String| String::from(t.trim()))
		.unwrap_or_default()
}

/// One cover card: `a[href=/manga/<slug>]` holding `img` and `h3`.
fn parse_card(link: &Element) -> Option<Manga> {
	let (key, _) = split_manga_link(&link.attr("href")?)?;
	let title = link.select_first("h3").map(|el: Element| text_of(&el))?;
	if title.is_empty() {
		return None;
	}
	let cover = link
		.select_first("img")
		.and_then(|el: Element| el.attr("src"))
		.and_then(cover_url);
	Some(Manga {
		url: Some(manga_url(&key)),
		key,
		title,
		cover,
		..Default::default()
	})
}

/// Some covers are wrapped in a resizing service, `...?url=https%3A%2F%2F...&w=250&q=60`, as
/// the official source handles. The original is behind the `url` parameter.
fn cover_url(src: String) -> Option<String> {
	let url = match src.split_once("url=") {
		Some((_, inner)) => inner
			.split('&')
			.next()
			.unwrap_or(inner)
			.replace("%3A", ":")
			.replace("%2F", "/"),
		None => src,
	};
	url.starts_with("http").then_some(url)
}

/// A list, search, genre or tag page. The paginator shows a `下一頁` button only when another
/// page follows; on the last page the link is there without one. A search without results
/// fills the page with 14 suggestions under `您可能喜歡`, which are not results.
pub fn parse_manga_list(html: Document) -> MangaPageResult {
	let mut entries: Vec<Manga> = Vec::new();
	if let Some(links) = html.select(LIST_CARDS) {
		for link in links {
			if let Some(manga) = parse_card(&link) {
				if !entries.iter().any(|m: &Manga| m.key == manga.key) {
					entries.push(manga);
				}
			}
		}
	}
	let has_next_page =
		!entries.is_empty() && html.select_first("a[aria-label='下一頁'] button").is_some();
	MangaPageResult {
		entries,
		has_next_page,
	}
}

/// Result grids are six wide on a large screen, the suggestions five.
const LIST_CARDS: &str = ".cardlist[class*='md:grid-cols-6'] .pb-2 a";

pub fn parse_mid(html: &Document) -> Option<String> {
	html.select_first("#mangachapters")?
		.attr("data-mid")
		.map(|m: String| String::from(m.trim()))
		.filter(|m: &String| !m.is_empty())
}

/// The details page, with the work's numeric id. The mirrors use two themes whose class names
/// differ, so the selectors lean on what both share. `None` when the page has no title.
pub fn parse_details(html: &Document, slug: &str) -> Option<(Manga, Option<String>)> {
	let heading = html.select_first("#info h1")?;
	let title = heading
		.own_text()
		.map(|t: String| String::from(t.trim()))
		.filter(|t: &String| !t.is_empty())?;
	let status = match heading
		.select_first("span")
		.map(|el: Element| text_of(&el))
		.as_deref()
	{
		Some("連載中") => MangaStatus::Ongoing,
		Some("完結") => MangaStatus::Completed,
		Some("停止更新") => MangaStatus::Cancelled,
		Some("休刊") => MangaStatus::Hiatus,
		_ => MangaStatus::Unknown,
	};

	let mut authors: Vec<String> = Vec::new();
	if let Some(links) = html.select("#info a[href*='/manga-author/']") {
		for link in links {
			let name = String::from(text_of(&link).trim_end_matches(',').trim());
			if !name.is_empty() && !authors.contains(&name) {
				authors.push(name);
			}
		}
	}

	let mut tags: Vec<String> = Vec::new();
	let mut viewer = Viewer::LeftToRight;
	if let Some(links) = html.select("#info a[href*='/manga-genre/'], #info a[href*='/manga-tag/']")
	{
		for link in links {
			let Some(href) = link.attr("href") else {
				continue;
			};
			let Some(at) = href.find("manga-") else {
				continue;
			};
			let path = href[at..].trim_end_matches('/');
			match path {
				"manga-genre/kr" | "manga-genre/cn" => viewer = Viewer::Webtoon,
				"manga-genre/jp" => viewer = Viewer::RightToLeft,
				// A list the site puts popular works on, not a genre.
				"manga-genre/hots" => continue,
				_ => {}
			}
			let text = text_of(&link);
			let name = text
				.trim_end_matches(',')
				.trim()
				.trim_start_matches('#')
				.trim();
			if name.is_empty() || tags.iter().any(|t: &String| t == name) {
				continue;
			}
			if !CATEGORIES.iter().any(|(_, known)| *known == name) {
				remember(&format!("tag_{name}"), path);
			}
			tags.push(String::from(name));
		}
	}

	let description = html
		.select_first("#info p.line-clamp-4")
		.map(|el: Element| text_of(&el))
		.filter(|d: &String| !d.is_empty());
	let cover = html
		.select_first("meta[property='og:image']")
		.and_then(|el: Element| el.attr("content"))
		.and_then(cover_url);

	let manga = Manga {
		key: String::from(slug),
		title,
		cover,
		authors: (!authors.is_empty()).then_some(authors),
		description,
		url: Some(manga_url(slug)),
		tags: (!tags.is_empty()).then_some(tags),
		status,
		viewer,
		..Default::default()
	};
	Some((manga, parse_mid(html)))
}

/// The chapter key of a reader page.
pub fn reader_chapter_key(html: &Document) -> Option<String> {
	let el = html.select_first("#chapterContent")?;
	let mid = el.attr("data-ms").filter(|s: &String| !s.is_empty())?;
	let id = el.attr("data-cs").filter(|s: &String| !s.is_empty())?;
	Some(format!("{mid}/{id}"))
}

// ---------------------------------------------------------------------------
// API answers
// ---------------------------------------------------------------------------

/// All 39 works checked on 2026-12-23 were `"0"`. The reader script hides the chapter titles
/// of `2` and `3`, so those are taken as adult. `1` has not been seen.
fn content_rating(data: &str) -> ContentRating {
	match json_field(data, "content_rating").map(|raw: &str| raw.trim_matches('"')) {
		Some("0") => ContentRating::Safe,
		Some("1") => ContentRating::Suggestive,
		Some("2" | "3") => ContentRating::NSFW,
		_ => ContentRating::Unknown,
	}
}

/// An id is a string in every answer seen, but the official source allows for numbers.
fn json_id(obj: &str) -> Option<&str> {
	json_field(obj, "id")
		.map(|raw: &str| raw.trim_matches('"'))
		.filter(|id: &&str| !id.is_empty() && *id != "null")
}

fn parse_chapter(obj: &str, slug: &str, mid: &str) -> Option<Chapter> {
	let id = json_id(obj)?;
	let attributes = json_field(obj, "attributes")?;
	let title = json_string(attributes, "title");
	let (chapter_number, volume_number) = title.as_deref().map_or((None, None), numbers);
	// `2026-09-08T10:59:27.078Z`: the fraction is optional, so parse the first 19 characters,
	// which are UTC. aidoku-test-runner does not know the quoted `'T'` literal.
	let date_uploaded = json_string(attributes, "updatedAt")
		.filter(|date: &String| date.len() >= 19 && date.is_char_boundary(19))
		.and_then(|date: String| parse_date(date[..19].replace('T', " "), "yyyy-MM-dd HH:mm:ss"));
	Some(Chapter {
		key: format!("{mid}/{id}"),
		title,
		chapter_number,
		volume_number,
		date_uploaded,
		url: json_string(attributes, "slug")
			.map(|part: String| format!("{}/{part}", manga_url(slug))),
		..Default::default()
	})
}

/// The rating and the chapters, newest first. `None` when the list is empty or any entry
/// cannot be read: the library drops chapters that are missing from a list.
pub fn parse_chapters(data: &str, slug: &str, mid: &str) -> Option<(ContentRating, Vec<Chapter>)> {
	let list = json_field(data, "chapters")?;
	if !list.starts_with('[') || !list.ends_with(']') {
		return None;
	}
	let mut seen: BTreeSet<&str> = BTreeSet::new();
	let mut chapters: Vec<Chapter> = Vec::new();
	for obj in json_items(list).into_iter().rev() {
		let chapter = parse_chapter(obj, slug, mid)?;
		if json_id(obj).is_some_and(|id: &str| seen.insert(id)) {
			chapters.push(chapter);
		}
	}
	if chapters.is_empty() {
		return None;
	}
	number_by_position(&mut chapters);
	Some((content_rating(data), chapters))
}

/// The host serving a chapter's images, as the reader script picks it: `line` 2 has its own,
/// every other value shares one. The route is the reader's setting.
fn image_host(route: Option<&str>, line: Option<&str>) -> String {
	let route = match route {
		Some("t") => "t",
		_ => "c",
	};
	let server = if line == Some("2") { "nd2" } else { "nd3" };
	format!("https://{route}-{server}-1.6wm.top")
}

/// The pages of a `getinfo` answer. An empty list or an entry without an address is an error:
/// a short chapter would be marked read.
pub fn parse_pages(data: &str) -> Result<Vec<Page>> {
	let images = json_field(data, "info")
		.and_then(|info: &str| json_field(info, "images"))
		.ok_or_else(|| error!("[godamanga2] no images in the chapter"))?;
	let raw = json_field(images, "images")
		.ok_or_else(|| error!("[godamanga2] no images in the chapter"))?;
	// The reader decodes a string and passes an array through as it is.
	let list = if raw.starts_with('"') {
		decoder::decode(raw.trim_matches('"'))?
	} else {
		String::from(raw)
	};
	if !list.starts_with('[') || !list.ends_with(']') {
		bail!("[godamanga2] the image list is cut off");
	}
	let host = image_host(
		defaults_get::<String>(IMAGE_ROUTE_KEY).as_deref(),
		json_field(images, "line"),
	);
	let pages = json_items(&list)
		.into_iter()
		.map(|item: &str| {
			let path = json_string(item, "url")
				.ok_or_else(|| error!("[godamanga2] an image has no address"))?;
			let url = if path.starts_with("http") {
				path
			} else {
				format!("{host}/{}", path.trim_start_matches('/'))
			};
			Ok(Page {
				content: PageContent::url(url),
				..Default::default()
			})
		})
		.collect::<Result<Vec<Page>>>()?;
	if pages.is_empty() {
		bail!("[godamanga2] the chapter has no images");
	}
	Ok(pages)
}

// ---------------------------------------------------------------------------
// Chapter and volume numbers
// ---------------------------------------------------------------------------

/// When no title in the list has a number, the position in the list (oldest is 1) is the
/// chapter number, so the tracker still has one to sync. A list that mixes numbered and
/// unnumbered titles keeps `None` for the unnumbered ones, as the official zh.jmcomic does.
/// The list is newest first, so the position is `len - index`.
fn number_by_position(chapters: &mut [Chapter]) {
	if !chapters
		.iter()
		.all(|c: &Chapter| c.chapter_number.is_none() && c.volume_number.is_none())
	{
		return;
	}
	let len = chapters.len();
	for (index, chapter) in chapters.iter_mut().enumerate() {
		chapter.chapter_number = Some((len - index) as f32);
	}
}

const NUMERALS: &str = "零〇一二三四五六七八九十百千两兩";

/// `12`, `12.5`, `十二`, `一千一百九十五`.
fn parse_number(text: &str) -> Option<f32> {
	if text.starts_with(|c: char| c.is_ascii_digit()) {
		return text.parse::<f32>().ok().filter(|n: &f32| n.is_finite());
	}
	let mut total = 0u32;
	let mut digit: Option<u32> = None;
	for c in text.chars() {
		let unit = match c {
			'十' => 10,
			'百' => 100,
			'千' => 1000,
			_ => {
				// Two digits in a row (`一二`) are not a number written this way, except after
				// a zero (`一百零五`).
				if digit.is_some_and(|d: u32| d != 0) {
					return None;
				}
				digit = Some(match c {
					'零' | '〇' => 0,
					'两' | '兩' => 2,
					_ => "一二三四五六七八九".chars().position(|d: char| d == c)? as u32 + 1,
				});
				continue;
			}
		};
		// A bare 十 is 10.
		total = total.saturating_add(digit.take().unwrap_or(1) * unit);
	}
	(!text.is_empty()).then(|| total.saturating_add(digit.unwrap_or(0)) as f32)
}

/// The number `text` starts with and what follows it.
fn leading_number(text: &str) -> Option<(f32, &str)> {
	let arabic = text.starts_with(|c: char| c.is_ascii_digit());
	let mut end = text
		.find(|c: char| {
			if arabic {
				!(c.is_ascii_digit() || c == '.')
			} else {
				!NUMERALS.contains(c)
			}
		})
		.unwrap_or(text.len());
	if arabic {
		// `47.活用环境` is chapter 47; `1.5` keeps its fraction.
		end = text[..end].trim_end_matches('.').len();
	}
	parse_number(&text[..end]).map(|number: f32| (number, &text[end..]))
}

/// Pull the chapter number out of a title: `第359话 …`, `第十二回`, `第16集`, and for the many
/// works that leave out the unit `187 …`, `013…`, `47.…`, `第171 …`. Dates, anniversaries,
/// leave notes and ranges (`2月23日请假条`, `3周年`, `4.26请假条`, `第9-12话`) and titles
/// without a number give `None`.
fn chapter_number(title: &str) -> Option<f32> {
	const UNITS: [char; 6] = ['話', '话', '回', '章', '集', '節'];
	let numbered = |idx: usize| leading_number(title[idx + '第'.len_utf8()..].trim_start());
	title
		.match_indices('第')
		.filter_map(|(idx, _)| numbered(idx))
		.find(|(_, rest)| rest.trim_start().starts_with(UNITS))
		.map(|(number, _)| number)
		// Ahead of a 第N without a unit, which only counts at the start of the title: the 第二
		// in `254 友谊第一，比赛第二` is not a chapter.
		.or_else(|| bare_number(title))
		.or_else(|| {
			title.starts_with('第').then(|| numbered(0))?.and_then(
				|(number, rest)| {
					(rest.is_empty() || rest.starts_with(char::is_whitespace)).then_some(number)
				},
			)
		})
}

/// The number of a title that starts with the bare number.
fn bare_number(title: &str) -> Option<f32> {
	if !title.starts_with(|c: char| c.is_ascii_digit())
		|| title.contains("请假")
		|| title.contains("停更")
	{
		return None;
	}
	let (number, rest) = leading_number(title)?;
	let mut following = rest.chars();
	let (next, second) = (following.next(), following.next());
	let is_other = match next {
		Some('-' | '~' | '～' | '、' | '/') => second.is_some_and(|c: char| c.is_ascii_digit()),
		// `3周年`, but `197周赤雄的下落` is chapter 197.
		Some('周') => second == Some('年'),
		Some('月' | '年' | '日' | '号' | '卷' | '冊' | '册') => true,
		_ => false,
	};
	(!is_other).then_some(number)
}

/// `第2季 第5话` → (Some(5), Some(2)), `第二季` → (None, Some(2)), `第3卷` → (None, Some(3)),
/// `第359话` → (Some(359), None). The same rules as zh.hipmh: a leading volume, season, part
/// or book is the volume, as the official zh.copymanga does. A volume followed by text that
/// is not a chapter (`第3卷 後記`) is an appendix of that volume and gets none, as the
/// official zh.zaimanhua does: it would share the volume's number with `第3卷` itself.
/// `机翻` (machine translated) is a note on the release and is left out first, or `第10卷机翻`
/// would count as an appendix.
pub fn numbers(title: &str) -> (Option<f32>, Option<f32>) {
	let title = title.replace("机翻", "").replace("機翻", "");
	let title = title.trim();
	if let Some((volume, unit, after)) = leading_volume(title) {
		let chapter = chapter_number(after);
		if unit == '卷' && !after.is_empty() && chapter.is_none() {
			return (None, None);
		}
		return (chapter, Some(volume));
	}
	(chapter_number(title), None)
}

/// A volume at the start of a title: its number, its unit and the trimmed rest. The `第` may
/// be left out (`3卷 第5話`) when the unit is followed by the end of the title, a space or `第`,
/// as in the official zh.boylove and zh.zaimanhua, so `3卷後記` and `三部曲` are not volumes.
fn leading_volume(title: &str) -> Option<(f32, char, &str)> {
	let marked = title.strip_prefix('第');
	let (volume, rest) = leading_number(marked.unwrap_or(title).trim_start())?;
	let rest = if marked.is_some() {
		rest.trim_start()
	} else {
		rest
	};
	let unit = rest.chars().next()?;
	if !matches!(unit, '卷' | '季' | '部' | '冊' | '册') {
		return None;
	}
	let after = &rest[unit.len_utf8()..];
	(marked.is_some()
		|| after.is_empty()
		|| after.starts_with(char::is_whitespace)
		|| after.starts_with('第'))
	.then(|| (volume, unit, after.trim()))
}

#[cfg(test)]
mod test {
	use super::*;
	use aidoku_test::aidoku_test;

	#[aidoku_test]
	fn categories_match_the_filter_sheet() {
		let filters = include_str!("../res/filters.json");
		let list = json_items(filters)[0];
		let strings = |key: &str| -> Vec<String> {
			json_items(json_field(list, key).unwrap())
				.into_iter()
				.map(|raw: &str| String::from(raw.trim_matches('"')))
				.collect()
		};
		let (ids, names) = (strings("ids"), strings("options"));
		assert_eq!(ids.len(), CATEGORIES.len() + 1);
		assert_eq!(names.len(), CATEGORIES.len() + 1);
		for (index, (id, name)) in CATEGORIES.iter().enumerate() {
			assert_eq!(
				(ids[index + 1].as_str(), names[index + 1].as_str()),
				(*id, *name)
			);
		}
	}

	#[aidoku_test]
	fn the_first_url_is_the_default() {
		let source = include_str!("../res/source.json");
		let urls = json_field(json_field(source, "info").unwrap(), "urls").unwrap();
		assert_eq!(json_items(urls)[0].trim_matches('"'), BASE_URL);
	}

	#[aidoku_test]
	fn custom_urls_are_tidied() {
		assert_eq!(
			normalize_base_url(" bzmh.org/ ").as_deref(),
			Some("https://bzmh.org")
		);
		assert_eq!(normalize_base_url("  "), None);
	}

	#[aidoku_test]
	fn categories_are_found_by_id_and_by_name() {
		assert_eq!(
			category_path("manga-tag/doushi").as_deref(),
			Some("manga-tag/doushi")
		);
		assert_eq!(category_path("都市").as_deref(), Some("manga-tag/doushi"));
		assert_eq!(category_path("沒有這個"), None);
	}

	#[aidoku_test]
	fn the_image_host_follows_the_line_and_the_route() {
		assert_eq!(image_host(None, Some("2")), "https://c-nd2-1.6wm.top");
		assert_eq!(image_host(Some("c"), Some("3")), "https://c-nd3-1.6wm.top");
		assert_eq!(image_host(Some("t"), Some("2")), "https://t-nd2-1.6wm.top");
		assert_eq!(image_host(Some("t"), None), "https://t-nd3-1.6wm.top");
	}

	#[aidoku_test]
	fn wrapped_covers_are_unwrapped() {
		assert_eq!(
			cover_url(String::from(
				"https://x.test/_next/image?url=https%3A%2F%2Fc.test%2Fa.webp&w=250&q=60"
			))
			.as_deref(),
			Some("https://c.test/a.webp")
		);
		assert_eq!(cover_url(String::from("data:image/gif;base64,AA")), None);
	}

	#[aidoku_test]
	fn a_broken_chapter_entry_rejects_the_list() {
		let good = r#"{"id":"7","attributes":{"title":"第1话","slug":"3-0"}}"#;
		let list = |items: &str| format!(r#"{{"content_rating":"0","chapters":[{items}]}}"#);
		let (rating, chapters) = parse_chapters(&list(good), "a", "3").expect("chapters");
		assert_eq!(rating, ContentRating::Safe);
		assert_eq!(chapters[0].key, "3/7");
		assert!(parse_chapters(&list(""), "a", "3").is_none());
		assert!(parse_chapters(&list(&format!("{good},{{}}")), "a", "3").is_none());
		assert!(parse_chapters("{}", "a", "3").is_none());
	}

	#[aidoku_test]
	fn incomplete_image_lists_are_errors() {
		let data =
			|images: &str| format!(r#"{{"info":{{"images":{{"images":{images},"line":2}}}}}}"#);
		assert_eq!(
			parse_pages(&data(r#"[{"url":"/a/1.webp"}]"#))
				.unwrap()
				.len(),
			1
		);
		assert!(parse_pages(&data("[]")).is_err());
		assert!(parse_pages(&data(r#"[{"url":"/a/1.webp"},{"order":1}]"#)).is_err());
		assert!(parse_pages(&data(r#""J7rnQ""#)).is_err());
		assert!(parse_pages(&data(r#"[{"url":"/a"},{"url":"/b""#)).is_err());
		assert!(parse_pages("{}").is_err());
	}

	/// Titles as they appear on the site (2026-12-23), then the shapes zh.hipmh settled.
	#[aidoku_test]
	fn numbers_come_from_the_title() {
		let cases: &[(&str, Option<f32>, Option<f32>)] = &[
			("第109话", Some(109.0), None),
			("254 友谊第一，比赛第二", Some(254.0), None),
			("友谊第一，比赛第二", None, None),
			("70级战将 第144话", Some(144.0), None),
			("11季瓷在哪？", Some(11.0), None),
			("3季", None, Some(3.0)),
			("009天赋异禀", Some(9.0), None),
			("110天才", Some(110.0), None),
			("197周赤雄的下落", Some(197.0), None),
			("12部落之战", Some(12.0), None),
			("23年10月7日公告", None, None),
			("4.26请假条", None, None),
			("第 12 话", Some(12.0), None),
			("第29.3话", Some(29.3), None),
			("第917话 913 御扶摇的抉择", Some(917.0), None),
			("第144话 70级战将？", Some(144.0), None),
			("187 在往哪看呢", Some(187.0), None),
			("013大奉王朝", Some(13.0), None),
			("47.活用环境", Some(47.0), None),
			("1.S级穿越者", Some(1.0), None),
			("0.序章", Some(0.0), None),
			("7", Some(7.0), None),
			("1885 碎星海篇-到底是何方神圣", Some(1885.0), None),
			("第171 下一轮！分生死吧", Some(171.0), None),
			("第一千一百九十五话：世界边沿", Some(1195.0), None),
			("第五百零四回", Some(504.0), None),
			("第二十五话", Some(25.0), None),
			("第十话", Some(10.0), None),
			("第16集", Some(16.0), None),
			("机翻39话", Some(39.0), None),
			("第72話機翻", Some(72.0), None),
			("第10卷机翻", None, Some(10.0)),
			("第08卷", None, Some(8.0)),
			("第一季完结话 第45话 治愈剑出现了", Some(45.0), Some(1.0)),
			("第9-12话（机翻）", None, None),
			("第6-7话", None, None),
			("第2024年5月8日公告", None, None),
			("2月23日请假条", None, None),
			("3周年福利", None, None),
			("9-12", None, None),
			("预告", None, None),
			("番外1", None, None),
			("第2季 第5話", Some(5.0), Some(2.0)),
			("第二季", None, Some(2.0)),
			("第3卷 後記", None, None),
			("3卷", None, Some(3.0)),
			("三卷", None, Some(3.0)),
			("01卷後記", None, None),
			("3卷第5話", Some(5.0), Some(3.0)),
			("三卷 第五話", Some(5.0), Some(3.0)),
			("一部分", None, None),
			("三部曲 第2話", Some(2.0), None),
			("卷三", None, None),
		];
		for (title, chapter, volume) in cases {
			assert_eq!(numbers(title), (*chapter, *volume), "{title}");
		}
	}

	#[aidoku_test]
	fn odd_input_does_not_panic() {
		assert_eq!(json_field("{\"中", "a"), None);
		assert_eq!(numbers(&format!("第{}话", "9".repeat(48))), (None, None));
		assert_eq!(split_manga_link("https://godamh.com/manga/page/2"), None);
	}

	#[aidoku_test]
	fn a_list_without_numbers_is_numbered_by_position() {
		let list = |titles: &[&str]| -> Vec<Option<f32>> {
			let items: Vec<String> = titles
				.iter()
				.enumerate()
				.map(|(i, t): (usize, &&str)| {
					format!(r#"{{"id":"{i}","attributes":{{"title":"{t}"}}}}"#)
				})
				.collect();
			let data = format!(r#"{{"chapters":[{}]}}"#, items.join(","));
			parse_chapters(&data, "a", "3")
				.unwrap()
				.1
				.iter()
				.map(|c: &Chapter| c.chapter_number)
				.collect()
		};
		// The API is oldest first, the result newest first.
		assert_eq!(
			list(&["预告", "番外", "公告"]),
			[Some(3.0), Some(2.0), Some(1.0)]
		);
		assert_eq!(list(&["预告", "第1话"]), [Some(1.0), None]);
	}
}

#[cfg(all(test, feature = "fixtures"))]
#[rustfmt::skip]
#[path = "fixture_tests/helper.rs"]
mod fixture_tests;
