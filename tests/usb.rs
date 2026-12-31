use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use super::*;

/// Tells what it receives, and answers requests with what they carry.
struct Echo(Sender<(u8, Vec<u8>)>);

impl Function for Echo {
    fn request(&mut self, setup: &Setup, data: &[u8]) -> Option<Vec<u8>> {
        (setup.request == 1).then(|| data.to_vec())
    }

    fn receive(&mut self, endpoint: u8, data: &[u8]) -> Option<(u8, Vec<u8>)> {
        self.0.send((endpoint, data.to_vec())).unwrap();
        (endpoint == 2).then(|| (0x82, data.to_vec()))
    }

    fn stream_ended(&mut self) {
        self.0.send((0xFF, vec![])).unwrap();
    }
}

/// The test plays the helper.
fn plug() -> (VirtualUsb, UnixStream, Receiver<(u8, Vec<u8>)>) {
    let (ours, helper) = UnixStream::pair().unwrap();
    let timeout = Some(Duration::from_secs(2));
    helper.set_read_timeout(timeout).unwrap();
    let (sender, seen) = channel();
    let device = VirtualUsb {
        helper: Arc::new(Mutex::new(ours.try_clone().unwrap())),
    };
    thread::spawn({
        let helper = device.helper.clone();
        move || serve(ours, &helper, Echo(sender))
    });
    (device, helper, seen)
}

#[test]
fn answers_what_the_host_asks() {
    let (_device, mut helper, _seen) = plug();
    for (id, request, answer) in [(1, 1, Some(vec![7])), (2, 9, None)] {
        let setup = [0xA1, request, 0, 0, 0, 0, 0, 0];
        let data = vec![7];
        let event = Event::Request { id, setup, data };
        event.write(&mut helper).unwrap();
        let expected = Order::Answer { id, data: answer };
        assert_eq!(Order::read(&mut helper).unwrap(), expected);
    }
}

#[test]
fn hears_what_the_host_sends() {
    let (_device, mut helper, seen) = plug();
    for endpoint in [1, 2] {
        let data = vec![endpoint];
        let event = Event::Received { endpoint, data };
        event.write(&mut helper).unwrap();
    }
    Event::StreamEnded.write(&mut helper).unwrap();
    let next = || seen.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!([next(), next()], [(1, vec![1]), (2, vec![2])]);
    assert_eq!(next(), (0xFF, vec![]));
    let (endpoint, message) = (0x82, vec![2]);
    let expected = Order::Push { endpoint, message };
    assert_eq!(Order::read(&mut helper).unwrap(), expected);
}

#[test]
fn sends_reports_until_dropped() {
    let (device, mut helper, _seen) = plug();
    let reports = vec![[1; 64], [2; 64]];
    device.update(0x84, reports.clone()).unwrap();
    let endpoint = 0x84;
    let expected = Order::Update { endpoint, reports };
    assert_eq!(Order::read(&mut helper).unwrap(), expected);
    drop(device);
    let end = Order::read(&mut helper).unwrap_err();
    assert_eq!(end.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn says_what_the_helper_complained_about() {
    let complain = |script: &str| {
        let mut command = Command::new("sh");
        command.args(["-c", script]).stderr(Stdio::piped());
        why(command.spawn().unwrap())
    };
    let reason = complain("echo no virtual ports >&2; exit 1").unwrap();
    assert_eq!(reason.to_string(), "no virtual ports");
    assert!(complain("exit 1").is_none());
}
