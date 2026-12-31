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
    assert_eq!(r.len(), 22);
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
        r#"{"ID":"a","Size":"1.5GiB","Shared":false}"#,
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
    x.schema = 3;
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

#[test]
fn modern_engine_v152_to_v157() {
    let a = engine(include_str!("../examples/engine-modern.json"), "local").unwrap();
    let m = a.modern.as_ref().unwrap();
    assert_eq!(m.image.as_ref().unwrap().bytes, Some(400000000));
    assert_eq!(m.image.as_ref().unwrap().total, Some(6));
    assert_eq!(m.image.as_ref().unwrap().active, Some(2));
    assert_eq!(m.container.as_ref().unwrap().bytes, Some(1234));
    assert_eq!(m.cache.as_ref().unwrap().bytes, Some(3000));
    assert!(m.volume.is_none());
    assert!(a.layers_size.is_none() && a.images.is_none());
    let t = engine(include_str!("../examples/engine-transition.json"), "local").unwrap();
    assert!(t.modern.as_ref().unwrap().transitional);
    assert!(t.layers_size.is_none());
    assert_eq!(
        t.modern.as_ref().unwrap().image.as_ref().unwrap().bytes,
        Some(500000000)
    );
}
#[test]
fn typed_source_scope_and_version() {
    let mut x = a();
    let mut y = b();
    x.schema = 2;
    y.schema = 2;
    let mut ex = engine(include_str!("../examples/engine-modern.json"), "same").unwrap();
    let mut ey = engine(include_str!("../examples/engine-transition.json"), "same").unwrap();
    ex.source = Some(EngineSource {
        api: "1.57".into(),
        store: "containerd".into(),
    });
    ey.source = Some(EngineSource {
        api: "1.52".into(),
        store: "classic".into(),
    });
    x.engine = Some(ex);
    y.engine = Some(ey);
    let r = compare(&x, &y).unwrap();
    assert!(r[10].change.is_none());
    assert_eq!(r[10].status, "conflicting_scope_or_source");
    y.engine.as_mut().unwrap().source = x.engine.as_ref().unwrap().source.clone();
    let mixed = y.engine.as_ref().unwrap().modern.as_ref().unwrap();
    assert!(mixed.transitional);
    let r = compare(&x, &y).unwrap();
    assert_eq!(r[10].change, Some(100000000));
    assert_eq!(r[10].status, "observed");
    assert_eq!(r[16].status, "missing");
}
#[test]
fn modern_edge_values_and_shape() {
    for raw in [
        r#"{"ImageUsage":{"TotalCount":0,"ActiveCount":1}}"#,
        r#"{"ImageUsage":[]}"#,
        r#"{"ImageUsage":{"TotalSize":-2}}"#,
    ] {
        assert!(engine(raw, "local").is_err())
    }
    let result = engine(
        r#"{"ImageUsage":{"TotalSize":0,"TotalCount":-1},"VolumeUsage":null}"#,
        "local",
    )
    .unwrap();
    let i = result.modern.unwrap().image.unwrap();
    assert_eq!(i.bytes, Some(0));
    assert_eq!(i.total, None);
}
#[test]
fn redacted_outputs_omit_local_details() {
    let (mut a, mut b) = (a(), b());
    a.scope = "private-alias".into();
    b.scope = a.scope.clone();
    let html = render(&a, &b, "html", true).unwrap();
    let json = render(&a, &b, "json", true).unwrap();
    for r in [html, json] {
        assert!(!r.contains("private-alias"));
        assert!(!r.contains("1900000000000"));
        assert!(r.contains("observ"))
    }
}
#[test]
fn unimplemented_live_fails_closed() {
    assert!(run(&["live-capture".into()])
        .unwrap_err()
        .contains("blocked"))
}

#[test]
fn strict_duplicate_input_keys_and_future_version_refused() {
    assert!(engine(r#"{"ImageUsage":{"TotalSize":1,"TotalSize":2}}"#, "e").is_err());
    assert!(builder(r#"{"ID":"a","Size":1,"Shared":false,"Shared":true}"#, "b").is_err());
    assert!(engine(r#"{"ImageUsage":{"TotalSize":18446744073709551615}}"#, "e").is_err());
    assert!(!valid_source(
        &EngineSource {
            api: "1.58".into(),
            store: "classic".into()
        },
        "typed-api"
    ));
}

#[test]
fn buildx_rounded_precision_and_comparison() {
    let got = builder(
        r#"{"ID":"a","Size":"33.55MB","Shared":false} {"ID":"b","Size":"12.5kB","Shared":true}"#,
        "chosen",
    )
    .unwrap();
    assert!(got.rounded);
    assert_eq!((got.private_bytes, got.shared_bytes), (33_550_000, 12_500));
    let (mut before, mut after) = (a(), b());
    before.schema = 2;
    after.schema = 2;
    after.builder.as_mut().unwrap().rounded = true;
    let r = compare(&before, &after).unwrap();
    assert_eq!(r[7].change, None);
    assert_eq!(r[8].change, None);
    assert_eq!(r[9].change, Some(4));
    before.builder.as_mut().unwrap().rounded = true;
    let r = compare(&before, &after).unwrap();
    assert_eq!(r[7].change, Some(134217728));
    assert!(r[7].measure.contains("approx."));
}
