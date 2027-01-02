//! Turns what the user does in the window into tasks.

use std::rc::Rc;
use std::sync::mpsc::Sender;

use padguin::cemuhook::Port;
use padguin::config::{Change, Key};
use padguin::gamepad::Mode;
use padguin::mouse::Gyro;
use padguin::named::Named;
use padguin::percent::Percent;
use padguin::protocol::buttons::Buttons;
use padguin::remap;
use padguin::request::Request;
use slint::{ComponentHandle, Model};

use crate::ui::{App, Do, State};
use crate::worker::Task;
use crate::{buttons, file, look, several, show};

pub fn connect(app: &App, tasks: &Sender<Task>) {
    let does = app.global::<Do>();
    let (tasks, files) = (tasks.clone(), tasks.clone());
    // Fails only if the program is ending.
    let send = Rc::new(move |task: Task| drop(tasks.send(task)));

    macro_rules! on {
        ($register:ident, |$app:ident $(, $argument:ident)*| $task:expr) => {{
            let (weak, send) = (app.as_weak(), send.clone());
            does.$register(move |$($argument),*| {
                let $app = weak.unwrap();
                let task: Option<Task> = $task;
                if let Some(task) = task {
                    send(task);
                }
            });
        }};
    }

    on!(on_start, |_app| Some(Task::Start));
    on!(on_set_autostart, |_app, on| Some(Task::Autostart(on)));
    on!(on_forget_problem, |_app| Some(Task::ForgetProblem));
    on!(on_stop, |_app| Some(Task::Stop));
    on!(on_set_look, |app, place| {
        let result = look::choose(&app, place);
        result.err().map(|e| Task::Complain(e.to_string()))
    });
    on!(on_set_usual_gamepad, |_app, name| {
        Mode::parse(&name).map(|mode| Task::Ask(Request::Mode(mode, None)))
    });
    on!(on_set_joins, |_app, on| {
        Some(Task::Ask(if on {
            Request::Join(None)
        } else {
            Request::Split(None)
        }))
    });
    does.on_open_file(move || file::open(files.clone()));

    on!(on_look_again, |app| {
        show::choose_player(&app, app.global::<State>().get_chosen());
        None
    });
    on!(on_choose_player, |app, place| {
        app.global::<State>().set_settings(false);
        show::choose_player(&app, place);
        None
    });
    on!(on_move_player, |app, from, to| {
        let numbers = show::move_player(&app, from as usize, to as usize);
        numbers.map(|(player, number)| Task::Ask(Request::Move(player, number)))
    });
    on!(on_find, |_app, player, level| {
        Some(Task::Ask(Request::Find(player as usize, percent(level))))
    });
    on!(on_split, |_app, player| {
        Some(Task::Ask(Request::Split(Some(player as usize))))
    });
    on!(on_join, |_app, player| Some(Task::Join(player as usize)));
    on!(on_pair, |_app, player| {
        Some(Task::Ask(Request::Pair(Some(player as usize))))
    });
    on!(on_disconnect, |_app, player| {
        Some(Task::Ask(Request::Disconnect(player as usize)))
    });

    on!(on_choose_scope, |app, place| {
        let game = app.global::<State>().get_scopes().row_data(place as usize);
        Some(Task::Open(
            game.filter(|_| place > 0).map(|g| g.to_string()),
        ))
    });
    on!(on_add_game, |_app, name| {
        let name = name.trim();
        (!name.is_empty()).then(|| Task::Open(Some(name.to_string())))
    });

    on!(on_assign, |app, button, target| {
        assign(&app, button, Some(target.to_string()))
    });
    on!(on_toggle, |app, button, one| toggle(&app, button, &one));
    on!(on_reset, |app, button| assign(&app, button, None));
    on!(on_reset_all, |app| {
        let is_on_table = app.global::<State>().get_on_table();
        Some(Task::Forget(vec![if is_on_table {
            Key::TableButtons
        } else {
            Key::Buttons
        }]))
    });
    on!(on_forget, |_app, names| {
        Some(Task::Forget(
            names.split(' ').filter_map(Key::parse).collect(),
        ))
    });
    on!(on_forget_game, |_app| Some(Task::ForgetGame));
    on!(on_set_gamepad, |app, name| set_gamepad(&app, &name));
    on!(on_set_vibration, |_app, level| {
        Some(Task::Change(Change::Vibration(percent(level))))
    });
    on!(on_set_xbox_letters, |_app, on| {
        Some(Task::Change(Change::XboxLetters(on)))
    });
    on!(on_set_table, |_app, on| Some(Task::Change(Change::Table(
        on
    ))));
    on!(on_set_table_speed, |_app, speed| {
        Some(Task::Change(Change::TableSpeed(speed)))
    });
    on!(on_set_gyro, |app, when| {
        let hold = app.global::<State>().get_gyro_button();
        let when = match when {
            0 => Gyro::Off,
            1 => Gyro::While(remap::button(&hold).unwrap_or(Buttons::ZL)),
            _ => Gyro::Always,
        };
        Some(Task::Change(Change::Gyro(when)))
    });
    on!(on_set_gyro_hold, |app, button| {
        let button = buttons::from_number(button);
        let button = button.map(|b| show::configured(&app, b));
        button.map(|b| Task::Change(Change::Gyro(Gyro::While(b))))
    });
    on!(on_set_gyro_speed, |_app, speed| {
        Some(Task::Change(Change::GyroSpeed(speed)))
    });
    on!(on_set_emulators, |_app, on| {
        Some(Task::Change(Change::Cemuhook(on)))
    });
    on!(on_set_emulators_port, |app, port| {
        Some(match port.parse::<Port>() {
            Ok(port) => {
                // The field shows it right away.
                let state = app.global::<State>();
                state.set_emulators_port(port.get().into());
                Task::Change(Change::CemuhookPort(port))
            }
            Err(e) => Task::Complain(format!("That port does not work: {e}")),
        })
    });
}

fn assign(app: &App, button: i32, target: Option<String>) -> Option<Task> {
    let button = buttons::from_number(button)?;
    // On a table, it does not matter how a Joy-Con is held.
    if app.global::<State>().get_on_table() {
        return Some(match target {
            Some(target) => Task::Change(Change::TableButton(button, target)),
            None => Task::Forget(vec![Key::TableButton(button)]),
        });
    }
    let button = show::configured(app, button);
    Some(match target {
        Some(target) => Task::Change(Change::Button(button, target)),
        None => Task::Forget(vec![Key::Button(button)]),
    })
}

fn toggle(app: &App, button: i32, one: &str) -> Option<Task> {
    let all = app.global::<State>().get_tags();
    let all = all.row_data(button as usize)?;
    assign(app, button, several::toggle(&all, one))
}

/// A game remembers its gamepad in its settings, and a player theirs until they leave.
/// If there is only one player, it is also for those who come later.
fn set_gamepad(app: &App, name: &str) -> Option<Task> {
    let state = app.global::<State>();
    let mode = Mode::parse(name);
    if state.get_scope() > 0 {
        return Some(Task::Change(
            mode.map_or(Change::Forget(Key::Mode), Change::Mode),
        ));
    }
    let players = state.get_players();
    let chosen = players.row_data(state.get_chosen() as usize)?;
    let player = (players.row_count() > 1).then_some(chosen.number as usize);
    Some(Task::Ask(Request::Mode(mode?, player)))
}

fn percent(level: i32) -> Percent {
    let level = level.clamp(0, 100) as u8;
    Percent::new(level).unwrap_or_default()
}
