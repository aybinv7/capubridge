mod capuchoo_wire {
    use std::collections::BTreeMap;
    use std::io::Read;

    use flate2::read::GzDecoder;
    use serde_json::{json, Value};

    use super::super::capuchoo::{
        build_segment, decode_header, log_time_for_test, report_note, SessionIdentity,
        SEGMENT_LIMIT_BYTES,
    };

    const SESSION: &str = "0b7e3c1a-1f2d-4c3b-9a8e-123456789abc";

    fn identity() -> SessionIdentity<'static> {
        SessionIdentity {
            session_id: SESSION,
            app_id: "com.capubridge.io",
            device_id: "5f0c2c43-7d1e-4f52-9d0b-3f6a8e1c2b4d",
            version: "3.3.0",
            os_version: Some("Windows 11 Pro"),
            webview: Some("131.0"),
        }
    }

    fn sections() -> BTreeMap<String, Value> {
        BTreeMap::from([
            (
                "report".to_string(),
                json!({ "kind": "bug", "title": "Body missing", "description": "4 MB upload" }),
            ),
            (
                "app-errors".to_string(),
                json!([{ "at": 1_000, "source": "toast", "message": "Could not copy", "detail": "Denied" }]),
            ),
            (
                "steps".to_string(),
                json!([{ "at": 900, "kind": "screen", "label": "network" }]),
            ),
        ])
    }

    fn lines(body: &[u8]) -> Vec<Value> {
        let mut text = String::new();
        GzDecoder::new(body)
            .read_to_string(&mut text)
            .expect("gzip");
        text.lines()
            .map(|line| serde_json::from_str(line).expect("ndjson"))
            .collect()
    }

    #[test]
    fn the_session_is_a_final_manual_report_on_the_web_platform() {
        let segment = build_segment(&identity(), &sections(), None, 5_000).expect("segment");
        let header = decode_header(&segment.header);
        let session = &header["session"];
        assert_eq!(session["sessionId"], SESSION);
        assert_eq!(session["platform"], "web");
        assert_eq!(session["start"], "manual");
        assert_eq!(session["mode"], "session");
        assert_eq!(session["note"], "[Problem] Body missing\n\n4 MB upload");
        assert_eq!(session["startedAt"], 1_000);
        let meta = &header["segment"];
        assert_eq!(meta["seq"], 0);
        assert_eq!(meta["final"], true);
        assert_eq!(meta["errors"], 1);
        assert_eq!(meta["endedAt"], 5_000);
        assert_eq!(meta["events"], segment.events);
    }

    #[test]
    fn the_body_holds_the_trigger_the_errors_the_rust_warnings_and_the_sections() {
        let log =
            "[2026-12-02][14:20:43][app][WARN] slow adb\n[2026-12-02][14:20:44][app][INFO] fine";
        let segment = build_segment(&identity(), &sections(), Some(log), 5_000).expect("segment");
        let events = lines(&segment.body);
        let console = |level: &str, needle: &str| {
            events.iter().any(|e| {
                e["k"] == "console"
                    && e["d"]["level"] == level
                    && e["d"]["text"].as_str().is_some_and(|t| t.contains(needle))
            })
        };
        assert!(events.iter().any(|e| e["k"] == "marker"
            && e["d"]["kind"] == "trigger"
            && e["d"]["trigger"] == "manual"));
        assert!(console("error", "Could not copy (Denied)"));
        assert!(console("warn", "slow adb"));
        assert!(!events
            .iter()
            .any(|e| e["k"] == "console"
                && e["d"]["text"].as_str().is_some_and(|t| t.contains("fine"))));
        assert!(events.iter().any(|e| e["d"]["kind"] == "capubridge-steps"));
        assert!(events.iter().any(|e| e["d"]["kind"] == "capubridge-log"));
        let times: Vec<i64> = events.iter().map(|e| e["t"].as_i64().expect("t")).collect();
        assert!(times.windows(2).all(|pair| pair[0] <= pair[1]));
    }

    #[test]
    fn the_note_names_the_kind_and_is_cut_to_the_wire_limit() {
        assert_eq!(
            report_note(&json!({ "kind": "idea", "title": "Export", "description": "" }))
                .as_deref(),
            Some("[Idea] Export")
        );
        assert_eq!(report_note(&json!({ "kind": "bug", "title": " " })), None);
        let long = report_note(&json!({ "title": "x".repeat(3000) })).expect("note");
        assert_eq!(long.chars().count(), 1000);
    }

    #[test]
    fn a_report_over_the_cap_sheds_the_log_first() {
        let mut big = String::new();
        let mut seed: u64 = 7;
        while big.len() < 3 * SEGMENT_LIMIT_BYTES {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            big.push_str(&format!("{seed:016x}"));
        }
        let segment = build_segment(&identity(), &sections(), Some(&big), 5_000).expect("segment");
        assert!(segment.body.len() <= SEGMENT_LIMIT_BYTES);
        assert_eq!(segment.dropped, ["capubridge-log"]);
    }

    /// Writes a real segment where CAPUCHOO_WIRE_FIXTURE points, so Capuchoo's own parser can check it.
    #[test]
    #[ignore]
    fn write_wire_fixture() {
        let Ok(dir) = std::env::var("CAPUCHOO_WIRE_FIXTURE") else {
            return;
        };
        let log = "[2026-12-02][14:20:43][app][WARN] slow adb";
        let segment = build_segment(&identity(), &sections(), Some(log), 5_000).expect("segment");
        let dir = std::path::Path::new(&dir);
        std::fs::write(dir.join("header.txt"), &segment.header).expect("header");
        std::fs::write(dir.join("body.ndjson.gz"), &segment.body).expect("body");
    }

    #[test]
    fn log_times_are_read_as_utc() {
        assert_eq!(
            log_time_for_test("[1970-01-02][00:00:01][a][WARN] x"),
            Some(86_401_000)
        );
        assert_eq!(
            log_time_for_test("[2026-12-02][14:20:43][a][WARN] x"),
            Some(1_796_221_243_000)
        );
        assert_eq!(log_time_for_test("no time here"), None);
    }
}

mod upload_target {
    use super::super::upload::{
        parse_server_url, read_or_create_device_id, status_message_for_test, target_for,
    };

    #[test]
    fn only_https_or_a_local_http_server_is_accepted() {
        assert_eq!(
            parse_server_url("https://reports.example.com").map(|u| u.to_string()),
            Some("https://reports.example.com/".to_string())
        );
        assert!(parse_server_url("http://localhost:4000").is_some());
        assert!(parse_server_url("http://reports.example.com").is_none());
        assert!(parse_server_url("  ").is_none());
        assert!(parse_server_url("ftp://example.com").is_none());
    }

    #[test]
    fn the_target_says_why_sending_is_off() {
        let off = target_for(None);
        assert!(!off.configured);
        assert!(off.reason.as_deref().is_some_and(|r| r.contains("not set")));
        let insecure = target_for(Some("http://reports.example.com"));
        assert!(!insecure.configured);
        assert!(insecure
            .reason
            .as_deref()
            .is_some_and(|r| r.contains("https")));
        let on = target_for(Some("https://reports.example.com/base"));
        assert!(on.configured);
        assert_eq!(on.host.as_deref(), Some("reports.example.com"));
        assert_eq!(on.reason, None);
    }

    #[test]
    fn the_device_id_is_created_once_and_kept() {
        let dir = tempfile::tempdir().expect("temp dir");
        let first = read_or_create_device_id(dir.path()).expect("id");
        assert!(uuid::Uuid::parse_str(&first).is_ok());
        assert_eq!(read_or_create_device_id(dir.path()).expect("id"), first);
    }

    #[test]
    fn server_answers_become_plain_messages() {
        assert!(status_message_for_test(404, None).contains("no app \"com.capubridge.io\""));
        assert!(status_message_for_test(429, Some("30")).contains("30 s"));
        assert!(status_message_for_test(400, None).contains("refused"));
        assert!(status_message_for_test(500, None).contains("failed"));
    }
}

mod upload_http {
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    use axum::body::Bytes;
    use axum::http::{HeaderMap, StatusCode};
    use axum::routing::post;
    use axum::Router;
    use serde_json::json;

    use super::super::capuchoo::{build_segment, decode_header, ReportSegment, SessionIdentity};
    use super::super::upload::{parse_server_url, send_segment};

    type Seen = Arc<Mutex<Vec<(String, String, usize)>>>;

    fn header_text(headers: &HeaderMap, name: &str) -> String {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string()
    }

    async fn serve(status: StatusCode) -> (String, Seen) {
        let seen: Seen = Arc::default();
        let store = seen.clone();
        let app = Router::new().route(
            "/api/recording/segments",
            post(move |headers: HeaderMap, body: Bytes| {
                let store = store.clone();
                async move {
                    store.lock().expect("lock").push((
                        header_text(&headers, "x-capuchoo-recording"),
                        header_text(&headers, "content-type"),
                        body.len(),
                    ));
                    status
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let port = listener.local_addr().expect("addr").port();
        tokio::spawn(async move { axum::serve(listener, app).await.expect("serve") });
        (format!("http://localhost:{port}"), seen)
    }

    fn segment() -> ReportSegment {
        let sections = BTreeMap::from([("report".to_string(), json!({ "title": "Hi" }))]);
        build_segment(
            &SessionIdentity {
                session_id: "0b7e3c1a-1f2d-4c3b-9a8e-123456789abc",
                app_id: "com.capubridge.io",
                device_id: "d",
                version: "3.3.0",
                os_version: None,
                webview: None,
            },
            &sections,
            None,
            1,
        )
        .expect("segment")
    }

    #[tokio::test]
    async fn posts_the_gzip_body_with_the_recording_header() {
        let (url, seen) = serve(StatusCode::CREATED).await;
        let segment = segment();
        let server = parse_server_url(&url).expect("url");
        send_segment(&server, "com.capubridge.io", &segment)
            .await
            .expect("sent");
        let seen = seen.lock().expect("lock");
        assert_eq!(seen.len(), 1);
        let (header, kind, size) = &seen[0];
        assert_eq!(kind, "application/octet-stream");
        assert_eq!(*size, segment.body.len());
        assert_eq!(decode_header(header)["session"]["note"], "[Problem] Hi");
    }

    #[tokio::test]
    async fn an_unknown_app_says_what_to_do() {
        let (url, _) = serve(StatusCode::NOT_FOUND).await;
        let server = parse_server_url(&url).expect("url");
        let error = send_segment(&server, "com.capubridge.io", &segment())
            .await
            .expect_err("404");
        assert!(error.contains("Create it in Capuchoo"), "{error}");
    }
}
