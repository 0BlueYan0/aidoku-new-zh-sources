//! Decodes the `images` string of `GET /api/v2/chapter/getinfo` into its JSON text.
//!
//! The site ships the algorithm as `/assets/runtime/chapter-decoder.js`. It is the scheme of
//! zh.hipmh with other constants, taken from the official `zh.godamanga`
//! (`json/chapter_decoder.rs`). The site can change them: when every chapter fails with
//! "unknown prefix or suffix", re-derive the constants as described in zh.hipmh's
//! `decoder.rs`. Unlike hipmh, the lists hold no decoy image (8 chapters checked 2026-12-23).

use aidoku::{
	alloc::{String, Vec},
	prelude::*,
	Result,
};

const PREFIX: &str = "J7r";
const MARKER1: &str = "kD";
const MARKER2: &str = "W4s";
const SUFFIX: &str = "nQ";
const GROUP: usize = 7;

const STD_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const CUSTOM_ALPHABET: &[u8] = b"_-9876543210abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Decode the encoded string into the JSON array of `{order, url}` it holds.
pub fn decode(input: &str) -> Result<String> {
	let body = input
		.strip_prefix(PREFIX)
		.and_then(|rest: &str| rest.strip_suffix(SUFFIX))
		.ok_or_else(|| error!("chapter images: unknown prefix or suffix"))?;
	if !body.is_ascii() {
		bail!("chapter images: non-ASCII payload");
	}

	let payload_len = body
		.len()
		.checked_sub(MARKER1.len() + MARKER2.len())
		.filter(|&len: &usize| len > 0)
		.ok_or_else(|| error!("chapter images: payload too short"))?;
	let a_len = payload_len / 3;
	let b_len = (payload_len - a_len) / 2;
	let c_len = payload_len - a_len - b_len;

	let marker1_end = b_len + MARKER1.len();
	let part2_end = marker1_end + c_len;
	let marker2_end = part2_end + MARKER2.len();

	let part1 = &body[..b_len];
	let marker1 = &body[b_len..marker1_end];
	let part2 = &body[marker1_end..part2_end];
	let marker2 = &body[part2_end..marker2_end];
	let part3 = &body[marker2_end..];
	if marker1 != MARKER1 || marker2 != MARKER2 || part3.len() != a_len {
		bail!("chapter images: markers not where expected");
	}

	let mut reordered = String::with_capacity(payload_len);
	reordered.push_str(part3);
	reordered.push_str(part1);
	reordered.push_str(part2);

	let mapped = map_alphabet(&unzigzag(reordered.as_bytes()))?;
	let json = base64_url_decode(&mapped)?;
	String::from_utf8(json).map_err(|_| error!("chapter images: invalid UTF-8"))
}

/// Reverse every odd group of `GROUP` bytes.
fn unzigzag(bytes: &[u8]) -> Vec<u8> {
	let mut out = Vec::with_capacity(bytes.len());
	for (block, chunk) in bytes.chunks(GROUP).enumerate() {
		if block % 2 == 1 {
			out.extend(chunk.iter().rev());
		} else {
			out.extend_from_slice(chunk);
		}
	}
	out
}

fn map_alphabet(bytes: &[u8]) -> Result<Vec<u8>> {
	bytes
		.iter()
		.map(|byte: &u8| {
			CUSTOM_ALPHABET
				.iter()
				.position(|c: &u8| c == byte)
				.map(|i: usize| STD_ALPHABET[i])
				.ok_or_else(|| error!("chapter images: character outside the alphabet"))
		})
		.collect()
}

fn base64_url_decode(bytes: &[u8]) -> Result<Vec<u8>> {
	let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
	let mut buffer = 0u32;
	let mut bits = 0u32;
	for &byte in bytes {
		let value = match byte {
			b'A'..=b'Z' => byte - b'A',
			b'a'..=b'z' => byte - b'a' + 26,
			b'0'..=b'9' => byte - b'0' + 52,
			b'-' => 62,
			b'_' => 63,
			b'=' => break,
			_ => bail!("chapter images: invalid base64"),
		};
		buffer = (buffer << 6) | u32::from(value);
		bits += 6;
		if bits >= 8 {
			bits -= 8;
			out.push((buffer >> bits) as u8);
			buffer &= (1 << bits) - 1;
		}
	}
	Ok(out)
}

#[cfg(test)]
mod test {
	use super::*;
	use aidoku_test::aidoku_test;

	#[aidoku_test]
	fn rejects_other_constants() {
		// zh.hipmh's prefix and suffix.
		assert!(decode("qM9abcVxdefpL0ghiZ7").is_err());
		assert!(decode("").is_err());
		assert!(decode("J7rnQ").is_err());
	}
}
