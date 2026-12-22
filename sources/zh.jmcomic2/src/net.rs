use aes::{
	Aes256,
	cipher::{BlockDecrypt, KeyInit, generic_array::GenericArray},
};
use aidoku::{
	Result,
	alloc::{String, Vec, format},
	bail, error,
	helpers::uri::encode_uri_component,
	imports::{
		net::{Request, RequestError, Response},
		std::current_date,
	},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use core::cell::{Cell, RefCell};
use serde::de::DeserializeOwned;

use crate::lines::{self, Choice, Line};
use crate::models::{ApiOuter, AuthData, BlockState, SearchResp, SettingData};
use crate::settings;

const DOMAIN_REFRESH_URLS: [&str; 3] = [
	"https://rup4a04-c02.tos-cn-hongkong.bytepluses.com/newsvr-2025.txt",
	"https://rup4a04-c01.tos-ap-southeast-1.bytepluses.com/newsvr-2025.txt",
	"https://rup4a04-c03.tos-cn-beijing.bytepluses.com.cn/newsvr-2025.txt",
];
const DOMAIN_REFRESH_SECRET: &str = "diosfjckwpqpdfjkvnqQjsik";

// the official source waits for the system default; a dead line would hold up every other one
const LIST_TIMEOUT: f64 = 5.0;
const SETTING_TIMEOUT: f64 = 10.0;

const JM_VERSION: &str = "2.1.15";
const JM_SECRET: &str = "185Hcomic3PAPP7R";

fn normalize_cdn_base(url: &str) -> Option<String> {
	let url = url.trim().trim_end_matches('/');
	(!url.is_empty() && url.starts_with("http")).then(|| url.into())
}

pub struct ApiContext {
	domain: RefCell<String>,
	mirrors: RefCell<Vec<String>>,
	pub cdn_base: String,
	failed: Cell<bool>,
	/// The settings this context was built for.
	pub choice: Choice,
}

impl ApiContext {
	pub fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
		let ts = current_ts();
		decode(self.receive(self.request(path, ts)?.send())?, ts)
	}

	pub fn get_pair<A: DeserializeOwned, B: DeserializeOwned>(
		&self,
		first: &str,
		second: &str,
	) -> Result<(A, B)> {
		let ts = current_ts();
		let requests = [self.request(first, ts)?, self.request(second, ts)?];
		let mut responses = Request::send_all(requests).into_iter();
		let first = self.receive(responses.next().ok_or_else(|| error!("缺少回應"))?)?;
		let second = self.receive(responses.next().ok_or_else(|| error!("缺少回應"))?)?;
		Ok((decode(first, ts)?, decode(second, ts)?))
	}

	// list items have no tags, so blocked albums are also looked up by search
	pub fn get_list<T: DeserializeOwned>(
		&self,
		path: &str,
		order: &str,
		category: &str,
		block: &mut BlockState,
	) -> Result<T> {
		let Some(keywords) = block.lookup() else {
			return self.get(path);
		};
		let lookup = url::search(&keywords, "site", order, category, 1);
		let (list, matches): (T, SearchResp) = self.get_pair(path, &lookup)?;
		block.hide(matches.content.into_iter().map(|item| item.id));
		Ok(list)
	}

	pub fn login(&self, username: &str, password: &str) -> Result<AuthData> {
		let ts = current_ts();
		let url = format!("https://{}{}", self.domain.borrow(), url::login_path());
		let body = format!(
			"username={}&password={}",
			encode_uri_component(username),
			encode_uri_component(password)
		);
		let request = with_auth(Request::post(&url)?, ts)
			.header("content-type", "application/x-www-form-urlencoded")
			.body(body.as_bytes());
		let auth: AuthData = decode(self.receive(request.send())?, ts)?;
		if !auth.is_valid() {
			bail!("登入回應無效");
		}
		Ok(auth)
	}

	pub fn is_usable(&self) -> bool {
		!self.failed.get()
	}

	// CDN hosts work across API domains, so reuse cdn_base without /setting
	pub fn get_with_mirrors<T: DeserializeOwned>(
		&self,
		path: &str,
		accept: impl Fn(&T) -> bool,
	) -> Result<T> {
		let mut fallback = match self.get::<T>(path) {
			Ok(resp) if accept(&resp) => return Ok(resp),
			Ok(resp) => Ok((resp, None)),
			Err(err) if self.is_usable() => return Err(err),
			Err(err) => Err(err),
		};
		let auth = settings::get_auth();
		let token = auth.as_ref().map(|auth| auth.jwt_token.as_str());
		let len = self.mirrors.borrow().len();
		for i in 0..len {
			let ts = current_ts();
			let req = {
				let mirrors = self.mirrors.borrow();
				let Some(domain) = mirrors.get(i) else {
					continue;
				};
				get_request_on_domain(domain, path, ts, token)
			};
			let Ok(resp) = req
				.and_then(|r| envelope(r.send()))
				.and_then(|outer| decode::<T>(outer, ts))
			else {
				continue;
			};
			if accept(&resp) {
				self.promote(i);
				return Ok(resp);
			}
			if fallback.is_err() {
				fallback = Ok((resp, Some(i)));
			}
		}
		let (resp, mirror) = fallback?;
		if let Some(i) = mirror {
			self.promote(i);
		}
		Ok(resp)
	}

	fn promote(&self, i: usize) {
		// a chosen line that answered stays in use; only this response came from a mirror
		if self.choice != Choice::Auto && self.is_usable() {
			return;
		}
		let mut mirrors = self.mirrors.borrow_mut();
		if let Some(next) = mirrors.get_mut(i) {
			core::mem::swap(&mut *self.domain.borrow_mut(), next);
			mirrors.rotate_left(i + 1);
			self.failed.set(false);
		}
	}

	fn request(&self, path: &str, ts: u64) -> Result<Request> {
		let auth = settings::get_auth();
		get_request_on_domain(
			&self.domain.borrow(),
			path,
			ts,
			auth.as_ref().map(|auth| auth.jwt_token.as_str()),
		)
	}

	fn receive(&self, resp: core::result::Result<Response, RequestError>) -> Result<ApiOuter> {
		envelope(resp).inspect_err(|_| self.failed.set(true))
	}
}

/// The domain to move away from, unless the settings changed since it failed.
fn failed_domain(old: Option<&ApiContext>, choice: &Choice) -> Option<String> {
	old.filter(|api| !api.is_usable() && api.choice == *choice)
		.map(|api| api.domain.borrow().clone())
}

/// `old` is the context being replaced.
pub fn context(old: Option<&ApiContext>, choice: Choice) -> Result<ApiContext> {
	let known = match choice {
		Choice::Custom(_) => Vec::new(),
		_ => lines::remember(fetch_lines()),
	};
	let failed = failed_domain(old, &choice);
	let mut domains = lines::candidates(known, &choice, failed.as_deref());
	if let Some((i, cdn_base)) = domains.iter().enumerate().find_map(|(i, domain)| {
		let ts = current_ts();
		let setting = get_request_on_domain(domain, url::setting_path(), ts, None)
			.and_then(|request| envelope(request.timeout(SETTING_TIMEOUT).send()))
			.and_then(|outer| decode::<SettingData>(outer, ts))
			.ok()?;
		Some((i, setting.img_host.as_deref().and_then(normalize_cdn_base)?))
	}) {
		domains.rotate_left(i + 1);
		if let Some(domain) = domains.pop() {
			return Ok(ApiContext {
				domain: RefCell::new(domain),
				mirrors: RefCell::new(domains),
				cdn_base,
				failed: Cell::default(),
				choice,
			});
		}
	}
	bail!("目前所有網域都暫時無法使用")
}

pub mod url {
	use aidoku::{
		alloc::{String, format},
		helpers::uri::encode_uri_component,
	};

	pub fn album(id: &str) -> String {
		format!("/album?id={}", id)
	}

	pub fn chapter(id: &str) -> String {
		format!("/chapter?id={}", id)
	}

	pub fn search(
		query: &str,
		search_type: &str,
		order: &str,
		category: &str,
		page: i32,
	) -> String {
		let q = encode_uri_component(query);
		if category.is_empty() {
			format!("/search?search_query={q}&search_type={search_type}&o={order}&page={page}")
		} else {
			let c = encode_uri_component(category);
			format!(
				"/search?search_query={q}&search_type={search_type}&o={order}&c={c}&page={page}"
			)
		}
	}

	pub fn filter(order: &str, category: &str, page: i32) -> String {
		if category.is_empty() {
			format!("/categories/filter?o={}&page={}", order, page)
		} else {
			let c = encode_uri_component(category);
			format!("/categories/filter?o={}&c={}&page={}", order, c, page)
		}
	}

	pub fn promote(page: i32) -> String {
		format!("/promote?page={}", page)
	}

	pub fn latest(page: i32) -> String {
		format!("/latest?page={page}")
	}

	pub fn promote_list(id: &str, page: i32) -> String {
		format!("/promote_list?id={id}&page={page}")
	}

	pub fn novels() -> &'static str {
		"/novels?o=mr&t=a"
	}

	pub fn search_novels(query: &str, order: &str) -> String {
		let q = encode_uri_component(query);
		format!("/search_novels?search_query={q}&o={order}")
	}

	pub fn novel(id: &str) -> String {
		format!("/novel?nid={id}")
	}

	pub fn novel_chapter(id: &str) -> String {
		format!("/novelchapters?ncid={id}")
	}

	pub fn setting_path() -> &'static str {
		"/setting"
	}

	pub fn login_path() -> &'static str {
		"/login"
	}
}

fn md5_hex(input: &[u8]) -> String {
	format!("{:x}", md5::compute(input))
}

fn current_ts() -> u64 {
	current_date() as u64
}

fn with_auth(request: Request, ts: u64) -> Request {
	request
		.header("token", &md5_hex(format!("{ts}{JM_SECRET}").as_bytes()))
		.header("tokenparam", &format!("{ts},{JM_VERSION}"))
}

fn derive_aes_key(secret: &str) -> [u8; 32] {
	let hex = md5_hex(secret.as_bytes());
	let mut key = [0u8; 32];
	key.copy_from_slice(hex.as_bytes());
	key
}

fn aes256_ecb_decrypt(mut data: Vec<u8>, key: &[u8; 32]) -> Result<Vec<u8>> {
	if data.is_empty() || !data.len().is_multiple_of(16) {
		bail!("回應資料長度異常：{}", data.len());
	}
	let cipher = Aes256::new_from_slice(key).map_err(|_| error!("解密器初始化失敗"))?;
	for chunk in data.as_chunks_mut::<16>().0 {
		cipher.decrypt_block(GenericArray::from_mut_slice(chunk));
	}
	let pad = *data.last().ok_or_else(|| error!("解密結果為空"))? as usize;
	if pad == 0 || pad > 16 || data.len() < pad {
		bail!("回應填充資料異常：{}", pad);
	}
	data.truncate(data.len() - pad);
	Ok(data)
}

fn decrypt_data(data_b64: &str, ts: u64) -> Result<Vec<u8>> {
	let key = derive_aes_key(&format!("{ts}{JM_SECRET}"));
	let ct = STANDARD
		.decode(data_b64.as_bytes())
		.map_err(|_| error!("回應解碼失敗"))?;
	let mut json = aes256_ecb_decrypt(ct, &key)?;
	let start = json
		.iter()
		.position(|b| matches!(b, b'{' | b'['))
		.unwrap_or(0);
	let end = json
		.iter()
		.rposition(|b| matches!(b, b'}' | b']'))
		.map_or(json.len(), |i| i + 1);
	if start >= end {
		bail!("回應邊界異常");
	}
	json.truncate(end);
	json.drain(..start);
	Ok(json)
}

fn envelope(resp: core::result::Result<Response, RequestError>) -> Result<ApiOuter> {
	let body = resp?.get_string()?;
	ApiOuter::parse(&body).map_err(|_| error!("外層回應解析失敗"))
}

fn decode<T: DeserializeOwned>(outer: ApiOuter, ts: u64) -> Result<T> {
	let Some(data) = outer.data else {
		match outer.error_msg.filter(|msg| !msg.is_empty()) {
			Some(msg) => bail!("{msg}"),
			None => bail!("外層回應解析失敗"),
		}
	};
	serde_json::from_slice(&decrypt_data(&data, ts)?).map_err(|_| error!("內容資料解析失敗"))
}

/// The site's current lines, from the first list file that answers.
pub fn fetch_lines() -> Option<Vec<Line>> {
	DOMAIN_REFRESH_URLS.iter().find_map(|url| {
		let text = Request::get(url)
			.ok()?
			.timeout(LIST_TIMEOUT)
			.string()
			.ok()?;
		decode_line_list(&text)
	})
}

pub fn decode_line_list(text: &str) -> Option<Vec<Line>> {
	let key = derive_aes_key(DOMAIN_REFRESH_SECRET);
	let text = text.trim().trim_start_matches('\u{feff}');
	let data = STANDARD.decode(text.as_bytes()).ok()?;
	lines::parse_lines(&aes256_ecb_decrypt(data, &key).ok()?)
}

fn get_request_on_domain(
	domain: &str,
	path: &str,
	ts: u64,
	bearer_token: Option<&str>,
) -> Result<Request> {
	let url = format!("https://{}{}", domain, path);
	let request = with_auth(Request::get(&url)?, ts);
	Ok(match bearer_token {
		Some(t) => request.header("Authorization", &format!("Bearer {t}")),
		None => request,
	})
}

#[cfg(test)]
pub mod test {
	use super::*;
	use aidoku_test::aidoku_test;

	pub fn offline(choice: Choice, failed: bool) -> ApiContext {
		ApiContext {
			domain: RefCell::new("a.invalid".into()),
			mirrors: RefCell::new(["b.invalid".into(), "c.invalid".into()].into()),
			cdn_base: String::new(),
			failed: Cell::new(failed),
			choice,
		}
	}

	fn domain_after_promote(choice: Choice, failed: bool) -> String {
		let api = offline(choice, failed);
		api.promote(0);
		assert!(api.is_usable());
		api.domain.into_inner()
	}

	#[aidoku_test]
	fn chosen_line_is_only_replaced_after_it_failed() {
		let line = Choice::Line("線路3".into());
		assert_eq!(domain_after_promote(line.clone(), false), "a.invalid");
		assert_eq!(domain_after_promote(line, true), "b.invalid");
		assert_eq!(domain_after_promote(Choice::Auto, false), "b.invalid");
	}

	#[aidoku_test]
	fn failed_domain_is_dropped_when_the_settings_change() {
		let api = offline(Choice::Auto, true);
		assert_eq!(
			failed_domain(Some(&api), &Choice::Auto).as_deref(),
			Some("a.invalid")
		);
		let line = Choice::Line("線路3".into());
		assert_eq!(failed_domain(Some(&api), &line), None);
		assert_eq!(failed_domain(None, &line), None);
		let working = offline(Choice::Auto, false);
		assert_eq!(failed_domain(Some(&working), &Choice::Auto), None);
	}
}
