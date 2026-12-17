//! Short-lived resume information. Never write a signed playback URL in plain text.
use crate::api::{Rendition, Streams};
use anyhow::{Result, ensure};
use std::{
    ptr,
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
};

fn transform(input: &[u8], protect: bool) -> Result<Vec<u8>> {
    ensure!(!input.is_empty() && input.len() <= 512 * 1024);
    let source = CRYPT_INTEGER_BLOB {
        cbData: input.len() as u32,
        pbData: input.as_ptr().cast_mut(),
    };
    let mut dest = CRYPT_INTEGER_BLOB::default();
    // SAFETY: DPAPI only reads source during this call and allocates dest on success.
    // No machine-wide key or interactive credential prompt is requested.
    unsafe {
        let ok = if protect {
            CryptProtectData(
                &source,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dest,
            )
        } else {
            CryptUnprotectData(
                &source,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dest,
            )
        };
        ensure!(ok != 0 && !dest.pbData.is_null());
        let result = std::slice::from_raw_parts(dest.pbData, dest.cbData as usize).to_vec();
        LocalFree(dest.pbData.cast());
        Ok(result)
    }
}

fn now() -> Option<u64> {
    Some(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs())
}

fn expires(link: &str) -> Option<u64> {
    let url = url::Url::parse(link).ok()?;
    if url.scheme() != "https" || !url.host_str()?.ends_with(".googlevideo.com") {
        return None;
    }
    url.query_pairs()
        .find(|(k, _)| k == "expire")?
        .1
        .parse()
        .ok()
}

pub fn seal(id: &str, streams: &Streams) -> Option<(Vec<u8>, u64)> {
    if streams.quality != "yt-dlp" || streams.choices.is_empty() {
        return None;
    }
    let time = now()?;
    let mut until = time + 2 * 3600;
    for choice in streams.choices.iter() {
        for link in std::iter::once(&choice.video).chain(choice.audio.iter()) {
            until = until.min(expires(link)?.checked_sub(120)?);
        }
    }
    if until <= time {
        return None;
    }
    let data = serde_json::to_vec(&(id, until, streams.height, streams.choices.as_slice())).ok()?;
    Some((transform(&data, true).ok()?, until))
}

pub fn open(id: &str, bytes: &[u8], cap: u32) -> Option<Streams> {
    let data = transform(bytes, false).ok()?;
    let (key, until, last_height, choices): (String, u64, u32, Vec<Rendition>) =
        serde_json::from_slice(&data).ok()?;
    if key != id || until <= now()? {
        return None;
    }
    // Resuming with a high Auto limit must not force a switch to a heavier codec.
    let cap = cap.min(last_height);
    let best = choices
        .iter()
        .filter(|c| c.height <= cap)
        .max_by_key(|c| c.height)?;
    Some(Streams {
        video: best.video.clone(),
        audio: best.audio.clone(),
        height: best.height,
        quality: "yt-dlp".into(),
        choices: choices.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protected_resume() {
        let link = format!(
            "https://media.googlevideo.com/video?expire={}&signature=private",
            now().unwrap() + 7200
        );
        let mut s = Streams {
            video: link.clone(),
            audio: None,
            height: 720,
            quality: "yt-dlp".into(),
            choices: vec![
                Rendition {
                    height: 720,
                    video: link.clone(),
                    audio: None,
                },
                Rendition {
                    height: 360,
                    video: link.clone(),
                    audio: None,
                },
            ]
            .into(),
        };
        let (mut bytes, _) = seal("a", &s).unwrap();
        assert!(!bytes.windows(7).any(|v| v == b"private"));
        assert_eq!(open("a", &bytes, 480).unwrap().height, 360);
        assert!(open("b", &bytes, 720).is_none());
        assert!(open("a", &bytes, 240).is_none());
        s.height = 360;
        let (lower, _) = seal("a", &s).unwrap();
        assert_eq!(open("a", &lower, 4320).unwrap().height, 360);
        bytes[0] ^= 1;
        assert!(open("a", &bytes, 720).is_none());
        std::sync::Arc::make_mut(&mut s.choices)[0].video =
            "https://media.googlevideo.com/video?expire=1".into();
        assert!(seal("a", &s).is_none());
    }
}
