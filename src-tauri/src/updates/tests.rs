use super::*;

pub(crate) fn exercise_fixture(agent: &Agent, root: &str, auth: &str) {
    let base = format!("{root}releases");
    let token = hex(&Sha256::digest(auth.as_bytes()));
    let suffix = Some("windows-x64-portable.zip");
    assert!(matches!(
        check(agent, &base, "", true, suffix),
        Err("access")
    ));
    let offer = check(agent, &base, &token, true, suffix).unwrap().unwrap();
    let mut output = tempfile::tempfile().unwrap();
    let state = Transfer::default();
    download(
        agent,
        &base,
        &token,
        &offer.package.unwrap(),
        &state,
        &mut output,
    )
    .unwrap();
    output.rewind().unwrap();
    let mut bytes = Vec::new();
    output.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, b"synthetic release package");
    assert_eq!(state.bytes.load(Ordering::Relaxed), bytes.len() as u64);
}

fn release(tag: &str) -> Release {
    Release {
        tag_name: tag.into(),
        draft: false,
        prerelease: false,
        assets: vec![],
    }
}
fn asset(name: &str) -> Asset {
    Asset {
        id: 3,
        name: name.into(),
        state: "uploaded".into(),
        size: 3,
        digest: Some(format!("sha256:{}", hex(&Sha256::digest(b"abc")))),
    }
}

#[test]
fn selects_semver_channel_and_skips_drafts_and_downgrades() {
    let current = Version::parse("1.0.0-beta.2").unwrap();
    let releases = || {
        vec![
            release("v1.0.0-beta.10"),
            release("v1.0.0-beta.9"),
            release("v0.9.9"),
            Release {
                draft: true,
                ..release("v3.0.0")
            },
            release("../bad"),
            Release {
                prerelease: true,
                ..release("v1.0.0-beta.3")
            },
        ]
    };
    assert_eq!(
        select(releases(), &current, true, None)
            .unwrap()
            .unwrap()
            .version
            .to_string(),
        "1.0.0-beta.10"
    );
    assert!(select(releases(), &current, false, None).unwrap().is_none());
    assert!(
        select(vec![release("v1.0.0-beta.2")], &current, true, None)
            .unwrap()
            .is_none()
    );
    assert!(matches!(select(vec![], &current, true, None), Err("empty")));
    assert!(
        !select(vec![release("v1.0.0")], &current, false, None)
            .unwrap()
            .unwrap()
            .preview
    );
}

#[test]
fn exact_asset_name_digest_state_and_platform_required() {
    let current = Version::parse("1.0.0").unwrap();
    let mut release = release("v1.1.0");
    let name = "Strigis-Reader-1.1.0-android-arm64-debug.apk";
    release.assets = vec![
        asset("Strigis-Reader-1.1.0-android-arm64-unsigned.apk"),
        asset("../Strigis-Reader-1.1.0-android-arm64-debug.apk"),
        Asset {
            digest: None,
            ..asset(name)
        },
        Asset {
            size: MAX_PACKAGE + 1,
            ..asset(name)
        },
        Asset {
            state: "new".into(),
            ..asset(name)
        },
    ];
    assert!(
        select(
            vec![release],
            &current,
            true,
            Some("android-arm64-debug.apk")
        )
        .unwrap()
        .unwrap()
        .package
        .is_none()
    );
}

#[test]
fn install_requires_the_verified_download_and_unchanged_cache() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path();
    let state = Transfer::default();
    let asset = asset("Strigis-Reader-1.1.0-android-arm64-signed.apk");
    let digest = asset.sha().unwrap().to_owned();
    let pending = Some(("1.1.0".to_owned(), asset));
    assert_eq!(
        checked_update(&pending, &digest, cache, &state),
        Err("expired")
    );
    std::fs::write(cache.join(APK), b"abc").unwrap();
    assert_eq!(
        checked_update(&None, &digest, cache, &state),
        Err("expired")
    );
    assert_eq!(
        checked_update(&pending, "other", cache, &state),
        Err("expired")
    );
    assert_eq!(
        checked_update(&pending, &digest, cache, &state),
        Ok("1.1.0")
    );
    std::fs::write(cache.join(APK), b"bad").unwrap();
    assert_eq!(
        checked_update(&pending, &digest, cache, &state),
        Err("integrity")
    );
    assert!(
        serde_json::from_value::<Request>(
            json!({"op":"install","digest":digest,"path":"other.apk"})
        )
        .is_err()
    );
}

#[test]
fn validates_downloads_and_limits_redirects() {
    let file = asset("file");
    let state = Transfer::default();
    for data in ["", "ab", "bad", "abcd"] {
        assert_eq!(
            verify(data.as_bytes(), &file, &state, Vec::new()),
            Err("integrity")
        );
    }
    state.cancelled.store(true, Ordering::Relaxed);
    assert_eq!(
        verify(&b"abc"[..], &file, &state, Vec::new()),
        Err("cancelled")
    );
    for url in [
        "https://evil.invalid",
        "http://objects.githubusercontent.com/",
        "https://objects.githubusercontent.com.evil.invalid/",
        "https://user@release-assets.githubusercontent.com/",
        "https://release-assets.githubusercontent.com:9443/test",
    ] {
        assert!(redirect(url).is_err());
    }
    assert!(redirect("https://release-assets.githubusercontent.com/path?query=signed").is_ok());
}
