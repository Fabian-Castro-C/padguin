//! Puts what the program knows in the window, touching only what changed.

use std::cell::RefCell;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use sw2pad::mouse::Gyro;
use sw2pad::named::Named;
use sw2pad::protocol::advertisement;
use sw2pad::protocol::buttons::Buttons;
use sw2pad::status::Emulators;
use sw2pad::{remap, status};

use crate::buttons;
use crate::order::{renumber, reorder};
use crate::ui::{App, Battery, Change, Kind, Player, State};
use crate::worker::{Seen, partner, playing};

const EVERY_GAME: &str = "Every game";
const BUTTONS_PAGE: i32 = 0;

thread_local! {
    /// The latest news, for what the window does on its own.
    static SEEN: RefCell<Seen> = RefCell::default();
}

/// Gives the window lists that can change in place.
pub fn prepare(app: &App) {
    let state = app.global::<State>();
    state.set_players(empty());
    state.set_scopes(empty());
    state.set_changes(empty());
    state.set_held(ModelRc::new(VecModel::from(vec![false; buttons::COUNT])));
    let none = vec![SharedString::default(); buttons::COUNT];
    state.set_tags(ModelRc::new(VecModel::from(none)));
}

pub fn show(app: &App, seen: &Seen) {
    let state = app.global::<State>();
    let before = state.get_players().row_data(state.get_chosen() as usize);
    let before = before.map(|p| p.number);

    state.set_running(seen.running);
    state.set_autostart(seen.autostart);
    state.set_problem(seen.problem.as_str().into());
    let players = &seen.status.players;
    let same = players
        .iter()
        .position(|p| Some(p.number as i32) == before)
        .unwrap_or(0);
    show_players(&state, players);
    show_settings(&state, seen);
    SEEN.replace(seen.clone());
    if before == players.get(same).map(|p| p.number as i32) {
        state.set_chosen(same as i32);
        follow_presses(&state, players.get(same));
    } else {
        choose_player(app, same as i32);
    }
    show_player(&state, seen);
}

/// Shows another player, with a button that their controller has.
pub fn choose_player(app: &App, place: i32) {
    let state = app.global::<State>();
    state.set_chosen(place);
    SEEN.with_borrow(|seen| {
        if let Some(player) = seen.status.players.get(place as usize) {
            let button = buttons::from_number(state.get_button()).unwrap_or_default();
            if !buttons::of(player).contains(button) {
                state.set_button(buttons::first(player));
            }
        }
        show_player(&state, seen);
    });
}

/// Puts a player in another place of the list right away, before sw2pad knows. Returns
/// their number and the one they should have.
pub fn move_player(app: &App, from: usize, to: usize) -> Option<(usize, usize)> {
    let state = app.global::<State>();
    SEEN.with_borrow_mut(|seen| {
        let players = &mut seen.status.players;
        let numbers = (players.get(from)?.number, players.get(to)?.number);
        if from == to {
            return None;
        }
        // The same controller stays on the screen.
        let mut order: Vec<_> = (0..players.len()).collect();
        reorder(&mut order, from, to);
        let chosen = state.get_chosen() as usize;
        let chosen = order.iter().position(|&i| i == chosen);
        renumber(players, from, to);
        show_players(&state, players);
        state.set_chosen(chosen.unwrap_or_default() as i32);
        show_player(&state, seen);
        Some(numbers)
    })
}

/// What the configuration calls a button of the chosen player.
pub fn configured(app: &App, button: Buttons) -> Buttons {
    let place = app.global::<State>().get_chosen() as usize;
    SEEN.with_borrow(|seen| match seen.status.players.get(place) {
        Some(player) => buttons::configured(player, button),
        None => button,
    })
}

/// Choosing a button is as easy as pressing it.
fn follow_presses(state: &State, player: Option<&status::Player>) {
    let Some(player) = player else { return };
    if state.get_page() != BUTTONS_PAGE {
        return;
    }
    let held = state.get_held();
    let is_new = |&i: &usize| {
        player.input.buttons.contains(Buttons(1 << i)) && held.row_data(i) == Some(false)
    };
    if let Some(button) = (0..buttons::COUNT).find(is_new) {
        state.set_button(button as i32);
    }
}

/// What depends on whose controller is on the screen.
fn show_player(state: &State, seen: &Seen) {
    let Some(player) = seen.status.players.get(state.get_chosen() as usize) else {
        return;
    };
    let numbers = 0..buttons::COUNT;
    let held = numbers.clone().map(|i| Buttons(1 << i));
    let held = held.map(|b| player.input.buttons.contains(b));
    fill(&state.get_held(), held.collect());
    let lean = |v: i8| f32::from(v) / 100.0;
    state.set_left_x(lean(player.input.left.x));
    state.set_left_y(lean(player.input.left.y));
    state.set_right_x(lean(player.input.right.x));
    state.set_right_y(lean(player.input.right.y));

    let own = buttons::of(player);
    let target = |i: usize| {
        let button = Buttons(1 << i);
        if !own.contains(button) {
            return "";
        }
        let name = buttons::configured(player, button);
        let changed = seen.choices.buttons.iter().find(|(from, _)| *from == name);
        changed.map_or("", |(_, to)| to.as_str())
    };
    fill(
        &state.get_tags(),
        numbers.clone().map(|i| target(i).into()).collect(),
    );
    let changes = numbers.filter(|&i| !target(i).is_empty());
    let changes = changes.map(|i| Change {
        bit: i as i32,
        from: buttons::label(Buttons(1 << i).names()[0]).into(),
        to: buttons::label(target(i)).into(),
    });
    fill(&state.get_changes(), changes.collect());
    let hold = remap::button(&state.get_gyro_button()).unwrap_or(Buttons::ZL);
    let hold = buttons::behind(player, hold).names().join("+");
    state.set_gyro_hold(buttons::label(&hold).into());
    // A game without a gamepad of its own uses that of each player.
    let mode = seen.choices.mode.filter(|_| seen.game.is_some());
    state.set_gamepad(mode.unwrap_or(player.mode).name().into());
}

fn show_players(state: &State, players: &[status::Player]) {
    let shown = state.get_players();
    let rows = players.iter().enumerate();
    let rows = rows.map(|(i, p)| player(p, players, shown.row_data(i)));
    fill(&shown, rows.collect());
}

fn show_settings(state: &State, seen: &Seen) {
    let choices = &seen.choices;
    let games = seen.games.iter().map(|g| g.as_str());
    let scopes = [EVERY_GAME].into_iter().chain(games);
    fill(&state.get_scopes(), scopes.map(Into::into).collect());
    let place = seen
        .games
        .iter()
        .position(|g| Some(g) == seen.game.as_ref());
    state.set_scope(place.map_or(0, |i| i as i32 + 1));
    state.set_playing(playing(&seen.status).map_or("", |p| p.as_str()).into());
    state.set_own_gamepad(seen.game.is_none() || choices.mode.is_some());
    state.set_vibration(choices.vibration.get().into());
    state.set_emulators(choices.cemuhook.enabled);
    state.set_emulators_port(choices.cemuhook.port.get().into());
    let is_blocked = matches!(seen.status.emulators, Emulators::Blocked(_));
    state.set_emulators_blocked(is_blocked);
    state.set_table(choices.mouse.table);
    state.set_table_speed(choices.mouse.table_speed.get());
    state.set_gyro_speed(choices.mouse.gyro_speed.get());
    state.set_gyro(match choices.mouse.gyro {
        Gyro::Off => 0,
        Gyro::While(button) => {
            state.set_gyro_button(button.names().join("+").as_str().into());
            1
        }
        Gyro::Always => 2,
    });
}

/// `shown` is what its row has now. A new list of batteries would count as a change,
/// and then everything about the player would be drawn again.
fn player(player: &status::Player, all: &[status::Player], shown: Option<Player>) -> Player {
    use advertisement::Model::{JoyConLeft, JoyConRight, ProController};
    let models: Vec<_> = player.controllers.iter().map(|c| c.model).collect();
    let (kind, name) = match models[..] {
        [ProController] => (Kind::Pro, ProController.label()),
        [JoyConLeft] => (Kind::Left, JoyConLeft.label()),
        [JoyConRight] => (Kind::Right, JoyConRight.label()),
        _ => (Kind::Pair, "Joy-Con 2 pair"),
    };
    let batteries = player.controllers.iter().filter_map(|c| c.power);
    let batteries = batteries.map(|power| Battery {
        percent: power.percent().into(),
        charging: power.charging,
        low: power.is_low(),
    });
    let shown = shown.map_or_else(empty, |row| row.batteries);
    fill(&shown, batteries.collect());
    Player {
        number: player.number as i32,
        kind,
        name: name.into(),
        gamepad: player.mode.label().into(),
        batteries: shown,
        paired: player.controllers.iter().all(|c| c.paired),
        can_join: partner(all, player.number).is_some(),
    }
}

fn empty<T: Clone + 'static>() -> ModelRc<T> {
    ModelRc::new(VecModel::default())
}

/// Makes a list equal to another one. Rows that stay the same are not drawn again.
fn fill<T: Clone + PartialEq + 'static>(model: &ModelRc<T>, new: Vec<T>) {
    let Some(model) = model.as_any().downcast_ref::<VecModel<T>>() else {
        return;
    };
    while model.row_count() > new.len() {
        model.remove(model.row_count() - 1);
    }
    for (i, item) in new.into_iter().enumerate() {
        match model.row_data(i) {
            None => model.push(item),
            Some(old) if old != item => model.set_row_data(i, item),
            Some(_) => {}
        }
    }
}
