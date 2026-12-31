use super::*;

#[test]
fn answers_requests_and_allows_only_one_listener() {
    let path = env::temp_dir().join(format!("padguin-test-{}.sock", std::process::id()));
    let (sender, events) = channel();
    // A leftover socket must not get in the way.
    drop(UnixListener::bind(&path).unwrap());
    listen_at(&path, sender.clone()).unwrap();
    assert!(listen_at(&path, sender).is_err());

    let status = Status {
        problems: vec!["just a test".into()],
        ..Status::default()
    };
    let answer = status.clone();
    thread::spawn(move || {
        for event in events {
            let Event::Requested { request, reply } = event else {
                continue;
            };
            let _ = reply.send(match request {
                Request::Status => Ok(answer.clone()),
                _ => Err("no such player".into()),
            });
        }
    });
    assert_eq!(send_to(&path, &Request::Status).unwrap(), status);
    let join = send_to(&path, &Request::Join(Some((8, 9)))).unwrap_err();
    assert_eq!(join.to_string(), "no such player");
    fs::remove_file(&path).unwrap();
}
