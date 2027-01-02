use std::cell::Cell;
use std::net::UdpSocket;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use super::answer::tests::floats;
use super::packet::tests::from_client;
use super::*;
use crate::event::Order;
use crate::gamepad::Mode;
use crate::grip::Grip;
use crate::mouse::Pointer;
use crate::players::{Device, NewPad, Players};
use crate::protocol::advertisement::Model;
use crate::protocol::buttons::Buttons;
use crate::protocol::motion::Motion;

/// Only remembers whether it goes by letters.
#[derive(Default)]
struct NoPad(Rc<Cell<bool>>);

impl Gamepad for NoPad {
    fn update(&mut self, _: &State) -> io::Result<()> {
        Ok(())
    }

    fn match_letters(&mut self, on: bool) {
        self.0.set(on);
    }
}

#[test]
fn leaves_the_letters_to_the_gamepad() {
    let goes_by_letters = Rc::new(Cell::new(false));
    let pad = NoPad(goes_by_letters.clone());
    let new = NewPad {
        id: 1,
        player: 1,
        mode: Mode::XboxOne,
    };
    let mut pad = Cemuhook::default().share(pad, new);
    pad.match_letters(true);
    assert!(goes_by_letters.get());
}

/// An emulator.
struct Program(UdpSocket);

impl Program {
    fn new(port: u16) -> Self {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.connect(("127.0.0.1", port)).unwrap();
        let patience = Some(Duration::from_secs(2));
        socket.set_read_timeout(patience).unwrap();
        Self(socket)
    }

    fn ask(&self, kind: u32, contents: &[u8]) {
        self.0.send(&from_client(kind, contents)).unwrap();
    }

    /// The contents of the next message.
    fn read(&self) -> Vec<u8> {
        let mut message = [0; 200];
        let size = self.0.recv(&mut message).unwrap();
        assert!(message.starts_with(b"DSUS"));
        message[20..size].to_vec()
    }

    /// Asks for everyone's data. The list that comes back means that it is done.
    fn follow(&self) {
        self.ask(request::DATA, &[0; 8]);
        self.taken();
    }

    /// Which slots have someone.
    fn taken(&self) -> [bool; 4] {
        self.ask(request::SLOT, &[4, 0, 0, 0, 0, 1, 2, 3]);
        std::array::from_fn(|slot| {
            let contents = self.read();
            assert_eq!((contents.len(), contents[0]), (12, slot as u8));
            contents[1] == 2
        })
    }
}

fn free_port() -> u16 {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.local_addr().unwrap().port()
}

fn at(port: u16) -> Settings {
    Settings {
        enabled: true,
        port: i64::from(port).try_into().unwrap(),
    }
}

fn players(cemuhook: &Cemuhook, grip: Grip, mode: Mode) -> Players<Shared<NoPad>> {
    let cemuhook = cemuhook.clone();
    let no_mouse = || -> io::Result<Box<dyn Pointer>> { Err(io::Error::other("no mouse")) };
    let create = move |new| Ok(cemuhook.share(NoPad::default(), new));
    Players::new(create, no_mouse, grip, mode)
}

fn connect(players: &mut Players<Shared<NoPad>>, id: u32, model: Model) -> Receiver<Order> {
    let (orders, inbox) = channel();
    let device = Device::new(id, model, true, orders);
    players.connect(device).unwrap();
    inbox
}

fn turning(clock: u32, gyro: [f32; 3], accel: [f32; 3]) -> State {
    State {
        buttons: Buttons::ZR,
        motion: Motion { gyro, accel, clock },
        ..State::default()
    }
}

#[test]
fn an_emulator_follows_every_player() {
    let (cemuhook, port) = (Cemuhook::default(), free_port());
    cemuhook.configure(at(port)).unwrap();
    let mut players = players(&cemuhook, Grip::Joined, Mode::Xbox360);
    let program = Program::new(port);
    assert_eq!(program.taken(), [false; 4]);

    let _inboxes = [Model::ProController, Model::JoyConLeft, Model::JoyConRight]
        .into_iter()
        .zip(1..)
        .map(|(model, id)| connect(&mut players, id, model))
        .collect::<Vec<_>>();
    assert_eq!(program.taken(), [true, true, false, false]);
    program.follow();

    let up = [0.0, 1.0, 0.0];
    players.moved(1, turning(100, [1.0, 2.0, 3.0], up)).unwrap();
    let pro = program.read();
    assert_eq!((pro.len(), pro[0], pro[11], pro[17]), (80, 0, 1, 0x02));
    assert_eq!(floats(&pro), [0.0, -1.0, 0.0, 1.0, -2.0, -3.0]);

    // In a pair, the right one aims.
    players.moved(2, turning(100, [9.0; 3], [9.0; 3])).unwrap();
    assert_eq!(floats(&program.read()), [0.0; 6]);
    players.moved(3, turning(100, [4.0, 5.0, 6.0], up)).unwrap();
    let pair = program.read();
    assert_eq!(pair[0], 1);
    assert_eq!(floats(&pair), [0.0, -1.0, 0.0, 4.0, -5.0, -6.0]);

    // Whoever leaves lets go of everything.
    players.disconnect(1).unwrap();
    let gone = program.read();
    assert_eq!((gone[0], gone[1], gone[11], gone[17]), (0, 0, 0, 0));
    assert_eq!(program.taken(), [false, true, false, false]);
}

#[test]
fn a_joycon_on_its_own_is_held_sideways() {
    let (cemuhook, port) = (Cemuhook::default(), free_port());
    cemuhook.configure(at(port)).unwrap();
    let mut players = players(&cemuhook, Grip::Separate, Mode::Ps5);
    let _inbox = connect(&mut players, 1, Model::JoyConRight);
    let program = Program::new(port);
    program.follow();
    let state = turning(0, [1.0, 2.0, 3.0], [0.1, 0.2, 0.3]);
    players.moved(1, state).unwrap();
    // Seen by the player, its X is what it calls -Z, and its Z is its X.
    let expected = [0.3, -0.2, -0.1, -3.0, -2.0, -1.0];
    assert_eq!(floats(&program.read()), expected);
}

#[test]
fn survives_another_kind_of_gamepad() {
    let (cemuhook, port) = (Cemuhook::default(), free_port());
    cemuhook.configure(at(port)).unwrap();
    let mut players = players(&cemuhook, Grip::Joined, Mode::Xbox360);
    let _inbox = connect(&mut players, 1, Model::ProController);
    let program = Program::new(port);
    program.follow();
    players.set_mode(Mode::Switch, None).unwrap();
    // Nobody left meanwhile.
    assert_eq!(program.read()[11], 1);
    assert_eq!(program.taken(), [true, false, false, false]);
}

#[test]
fn opens_and_closes_when_the_user_says() {
    let (cemuhook, port) = (Cemuhook::default(), free_port());
    let is_free = || UdpSocket::bind(("127.0.0.1", port)).is_ok();
    // Many times, because a thread that takes long to end would keep the port.
    for _ in 0..50 {
        cemuhook.configure(at(port)).unwrap();
        cemuhook.configure(at(port)).unwrap();
        assert!(!is_free());
        let off = Settings {
            enabled: false,
            ..at(port)
        };
        cemuhook.configure(off).unwrap();
        assert!(is_free());
    }
    cemuhook.configure(at(port)).unwrap();
    let other = free_port();
    cemuhook.configure(at(other)).unwrap();
    assert!(is_free());
    assert_eq!(Program::new(other).taken(), [false; 4]);
}

#[test]
fn controllers_work_without_the_port() {
    let taken = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let cemuhook = Cemuhook::default();
    assert!(cemuhook.configure(at(port)).is_err());
    let mut players = players(&cemuhook, Grip::Joined, Mode::Ps5);
    let _inbox = connect(&mut players, 1, Model::ProController);
    players.moved(1, State::default()).unwrap();
    // It works as soon as the other program ends.
    drop(taken);
    cemuhook.configure(at(port)).unwrap();
    assert_eq!(Program::new(port).taken(), [true, false, false, false]);
}
