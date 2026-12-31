use super::*;
fn a() -> Snap {
    decode(include_str!("../examples/before.json")).unwrap()
}
fn b() -> Snap {
    decode(include_str!("../examples/after.json")).unwrap()
}
#[test]
fn observed_deltas() {
    let r = compare(&a(), &b()).unwrap();
    assert_eq!(r.len(), 10);
    assert_eq!(r[0].change, Some(-805306368));
    assert_eq!(r[1].change, Some(536870912));
    assert_eq!(r[2].change, Some(536870912));
    assert_eq!(r[5].change, Some(1));
    assert_eq!(r[9].change, Some(4))
}
#[test]
fn unknown_never_zero() {
    let mut x = b();
    x.vhd = None;
    x.engine = None;
    x.builder = None;
    let r = compare(&a(), &x).unwrap();
    assert!(r.iter().skip(1).all(|r| r.change.is_none()));
}
#[test]
fn mismatches_are_localized() {
    let mut x = b();
    x.vhd.as_mut().unwrap().identity = Some("different".into());
    x.engine.as_mut().unwrap().scope = "other".into();
    let r = compare(&a(), &x).unwrap();
    assert!(r[1..6].iter().all(|r| r.change.is_none()));
    assert!(r[7].change.is_some())
}
#[test]
fn clock_and_identity() {
    for x in [
        a(),
        {
            let mut x = b();
            x.scope = "x".into();
            x
        },
        {
            let mut x = b();
            x.disk_id = "y".into();
            x
        },
        {
            let mut x = b();
            x.origin = "windows".into();
            x
        },
    ] {
        assert!(compare(&a(), &x).is_err())
    }
}
#[test]
fn sanitize_engine() {
    let e=engine(r#"{"LayersSize":220,"Images":[{"SharedSize":120,"RepoTags":["sensitive"]},{"SharedSize":120}],"Volumes":[{"Name":"do-not-keep"}]}"#,"local").unwrap();
    assert_eq!(e.layers_size, Some(220));
    assert_eq!(e.with_shared, Some(2));
    let s = serde_json::to_string(&e).unwrap();
    assert!(!s.contains("sensitive"));
    assert!(!s.contains("do-not-keep"))
}
#[test]
fn engine_absent_and_negative() {
    let e = engine(
        r#"{"LayersSize":-1,"Images":[{"SharedSize":2},{"SharedSize":-1}]}"#,
        "local",
    )
    .unwrap();
    assert_eq!(e.layers_size, None);
    assert_eq!(e.with_shared, None);
    assert_eq!(e.images, Some(2));
    assert_eq!(
        engine(r#"{"LayersSize":0,"Images":[]}"#, "local")
            .unwrap()
            .with_shared,
        Some(0)
    );
    assert!(engine(r#"{"Images":[17]}"#, "local").is_err());
    assert!(engine("{}", "local").is_err())
}
#[test]
fn buildx_stream_and_privacy() {
    let b=builder("{\"ID\":\"a\",\"Size\":\"12\",\"Shared\":true,\"Description\":\"private ARG\"}\n{\"ID\":\"b\",\"Size\":7,\"Shared\":false}","chosen").unwrap();
    assert_eq!((b.shared_bytes, b.private_bytes, b.records), (12, 7, 2));
    assert!(!serde_json::to_string(&b).unwrap().contains("private ARG"))
}
#[test]
fn reject_bad_buildx() {
    for s in [
        "",
        "{}",
        "[]",
        r#"{"ID":"a","Size":"1.5GB","Shared":false}"#,
        r#"{"ID":"a","Size":1,"Shared":false} {"ID":"a","Size":1,"Shared":false}"#,
        r#"{"ID":"a","Size":18446744073709551615,"Shared":true} {"ID":"b","Size":1,"Shared":true}"#,
    ] {
        assert!(builder(s, "chosen").is_err())
    }
}
#[test]
fn safe_labels_and_ids() {
    for s in ["", "<script>", "a/b", "\u{1b}", "\n", "a b"] {
        assert!(tag(s).is_err())
    }
    let mut x = b();
    x.engine.as_mut().unwrap().with_shared = Some(999);
    assert!(validate(&x).is_err())
}
#[test]
fn unsupported_schema() {
    let mut x = a();
    x.schema = 2;
    assert!(validate(&x).is_err());
    assert!(decode(r#"{"schema":1,"surprise":23}"#).is_err())
}
#[test]
fn readable_receipt() {
    let (a, b) = (a(), b());
    let h = report::html(&a, &b, &compare(&a, &b).unwrap());
    assert!(h.contains("SYNTHETIC EXAMPLE"));
    assert!(h.contains("never add"));
    assert!(h.contains("Content-Security-Policy"));
    assert!(!h.contains("fixture-volume"));
    assert!(!h.contains("fixture-vhd"));
    assert!(!h.contains("<script"))
}
#[test]
fn cli_rejects_guesswork() {
    assert!(parse(&["--disk".into()], &["--disk"]).is_err());
    assert!(parse(
        &["--disk".into(), "a".into(), "--disk".into(), "b".into()],
        &["--disk"]
    )
    .is_err());
    assert!(run(&["clean".into()]).is_err())
}

#[test]
fn docker_cli_rounding_is_separate() {
    let e = engine(include_str!("../examples/engine-summary.jsonl"), "fixture").unwrap();
    assert_eq!(e.cli_approx_bytes, Some(314_600_000));
    assert_eq!(e.layers_size, None);
    assert_eq!(e.images, Some(2));
    for bad in [
        r#"{"Type":"Images","Size":"1.2GiB"}"#,
        r#"{"Type":"Images","Size":"-3MB"}"#,
        r#"{"Type":"Images","Size":"1GB"} {"Type":"Images","Size":"2GB"}"#,
    ] {
        assert!(engine(bad, "fixture").is_err());
    }
}
#[test]
fn unrelated_host_change_is_not_attributed() {
    let mut x = a();
    x.captured_unix_ms += 1000;
    x.free_bytes -= 10000;
    let r = compare(&a(), &x).unwrap();
    assert_eq!(r[0].change, Some(-10000));
    assert_eq!(r[1].change, Some(0));
    assert_eq!(r[3].change, Some(0));
    assert_eq!(r[7].change, Some(0));
    assert!(report::text(&r).contains("not build attribution"));
}
