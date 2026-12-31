use std::io::{Read, Write};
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

/// A device plugged into the test instead of the kernel.
fn plug() -> (VirtualUsb, UnixStream, Receiver<(u8, Vec<u8>)>) {
    let (ours, kernels) = UnixStream::pair().unwrap();
    let timeout = Some(Duration::from_secs(2));
    kernels.set_read_timeout(timeout).unwrap();
    let (owner, watch) = Watch::new(OwnedFd::from(ours.try_clone().unwrap())).unwrap();
    let host = Arc::new(Mutex::new(Host::new(ours.try_clone().unwrap())));
    let (sender, seen) = channel();
    let descriptors = Descriptors {
        device: vec![18, 1],
        configuration: vec![],
        strings: vec![],
        report: &[],
    };
    thread::spawn({
        let host = host.clone();
        move || serve(ours, &watch, &host, &descriptors, Echo(sender))
    });
    let device = VirtualUsb {
        host,
        _owner: owner,
    };
    (device, kernels, seen)
}

fn message(words: [u32; 10], rest: &[u8]) -> Vec<u8> {
    let words = words.iter().flat_map(|w| w.to_be_bytes());
    words.chain(rest.iter().copied()).collect()
}

fn ask(id: u32, endpoint: u32, size: u32, setup: [u8; 8]) -> Vec<u8> {
    message([1, id, 1, 1, endpoint, 0, size, 0, 0, 0], &setup)
}

/// Returns the message, the status and the data of an answer.
fn answer(kernel: &mut UnixStream, size: usize) -> (u32, i32, Vec<u8>) {
    let mut bytes = vec![0; 48 + size];
    kernel.read_exact(&mut bytes).unwrap();
    let word = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
    (word(4), word(20) as i32, bytes[48..].to_vec())
}

#[test]
fn answers_requests() {
    let (_device, mut kernel, _seen) = plug();
    let setup = [0x80, 6, 0, 1, 0, 0, 18, 0];
    kernel.write_all(&ask(1, 0, 18, setup)).unwrap();
    assert_eq!(answer(&mut kernel, 2), (1, 0, vec![18, 1]));
    kernel.write_all(&ask(2, 0, 18, [0xA1; 8])).unwrap();
    assert_eq!(answer(&mut kernel, 0), (2, -32, vec![]));
}

#[test]
fn commands_get_an_answer_on_another_endpoint() {
    let (_device, mut kernel, _seen) = plug();
    let command = |id, byte| {
        message(
            [1, id, 1, 0, 2, 0, 1, 0, 0, 0],
            &[0, 0, 0, 0, 0, 0, 0, 0, byte],
        )
    };
    for id in [1, 2] {
        kernel.write_all(&command(id, id as u8 + 6)).unwrap();
        assert_eq!(answer(&mut kernel, 0), (id, 0, vec![]));
    }
    // None of them gets lost.
    for id in [3, 4] {
        kernel.write_all(&ask(id, 2, 64, [0; 8])).unwrap();
        assert_eq!(answer(&mut kernel, 1), (id, 0, vec![id as u8 + 4]));
    }
}

#[test]
fn reports_wait_for_the_host_and_the_host_for_reports() {
    let (device, mut kernel, _seen) = plug();
    // Nobody reads the first one in time.
    device.update(0x84, &[[1; 64]]).unwrap();
    device.update(0x84, &[[2; 64]]).unwrap();
    kernel.write_all(&ask(1, 4, 64, [0; 8])).unwrap();
    assert_eq!(answer(&mut kernel, 64), (1, 0, vec![2; 64]));

    kernel.write_all(&ask(2, 4, 64, [0; 8])).unwrap();
    kernel.write_all(&ask(3, 4, 64, [0; 8])).unwrap();
    let cancel = message([2, 4, 1, 0, 0, 2, 0, 0, 0, 0], &[0; 8]);
    kernel.write_all(&cancel).unwrap();
    assert_eq!(answer(&mut kernel, 0), (4, -104, vec![]));
    device.update(0x84, &[[3; 64]]).unwrap();
    assert_eq!(answer(&mut kernel, 64), (3, 0, vec![3; 64]));
}

#[test]
fn streams_take_their_time_and_end() {
    let (_device, mut kernel, seen) = plug();
    let started = Instant::now();
    // 20 packets, one each millisecond, without data.
    let packets = [0; 8 + 20 * 16];
    let stream = message([1, 1, 1, 0, 1, 0, 0, 0, 20, 8], &packets);
    kernel.write_all(&stream).unwrap();
    assert_eq!(answer(&mut kernel, 20 * 16).0, 1);
    assert!(started.elapsed() >= Duration::from_millis(20));
    let next = || seen.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!((next(), next()), ((1, vec![]), (0xFF, vec![])));
}

#[test]
fn dropping_it_unplugs_it() {
    let (device, mut kernel, _seen) = plug();
    drop(device);
    assert_eq!(kernel.read(&mut [0; 1]).unwrap(), 0);
}
