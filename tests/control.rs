use super::*;

#[test]
fn requests_survive_the_trip() {
    for request in [
        Request::Join(None),
        Request::Join(Some((1, 2))),
        Request::Split(None),
        Request::Split(Some(3)),
        Request::Mode(Mode::Xbox, None),
        Request::Mode(Mode::Ps5, Some(2)),
    ] {
        let line = request.encode();
        let words: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(Request::parse(&words), Some(request));
    }
    for bad in [
        &["join", "1"][..],
        &["split", "x"],
        &["split", "-1"],
        &["mode"],
        &["mode", "wii"],
        &[],
    ] {
        assert_eq!(Request::parse(bad), None);
    }
}

#[test]
fn answers_requests_and_allows_only_one_listener() {
    let path = env::temp_dir().join(format!("sw2pad-test-{}.sock", std::process::id()));
    let (sender, events) = channel();
    // A leftover socket must not get in the way.
    drop(UnixListener::bind(&path).unwrap());
    listen_at(&path, sender.clone()).unwrap();
    assert!(listen_at(&path, sender).is_err());

    thread::spawn(move || {
        for event in events {
            let Event::Requested { request, reply } = event else {
                continue;
            };
            let _ = reply.send(match request {
                Request::Split(_) => Ok("Player 1\nPlayer 2".into()),
                _ => Err("no such player".into()),
            });
        }
    });
    let split = send_to(&path, &Request::Split(None)).unwrap();
    assert_eq!(split, "Player 1\nPlayer 2");
    let join = send_to(&path, &Request::Join(Some((8, 9)))).unwrap_err();
    assert_eq!(join.to_string(), "no such player");
    fs::remove_file(&path).unwrap();
}
