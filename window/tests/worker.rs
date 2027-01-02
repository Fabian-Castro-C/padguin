use super::*;
use padguin::gamepad::Mode;
use padguin::profile::Game;
use padguin::status::{Controller, Input};

fn player(number: usize, models: &[Model]) -> Player {
    let controller = |&model| Controller {
        model,
        paired: true,
        power: None,
        hz: None,
    };
    Player {
        number,
        mode: Mode::Ps5,
        joined: models.len() > 1,
        controllers: models.iter().map(controller).collect(),
        input: Input::default(),
        output: Input::default(),
    }
}

#[test]
fn joins_with_the_side_that_is_missing() {
    let (left, right) = (Model::JoyConLeft, Model::JoyConRight);
    let players = [
        player(1, &[left]),
        player(2, &[Model::ProController]),
        player(3, &[left]),
        player(4, &[right]),
    ];
    assert_eq!(partner(&players, 3), Some(4));
    assert_eq!(partner(&players, 4), Some(1));
    assert_eq!(partner(&players, 2), None);
    assert_eq!(partner(&players, 9), None);
    let pair = [player(1, &[left, right]), player(2, &[left])];
    assert_eq!(partner(&pair, 2), None);
}

#[test]
fn lists_each_game_once() {
    let mut seen = Seen::default();
    seen.choices.games = vec!["Fall Guys".into()];
    seen.status.game = Some(Game {
        label: "Fall Guys: Ultimate".into(),
        key: Some("Fall Guys".into()),
    });
    assert_eq!(games(&seen), ["Fall Guys"]);
    seen.status.game = Some(Game {
        label: "Hades".into(),
        key: None,
    });
    seen.game = Some("Celeste".into());
    assert_eq!(games(&seen), ["Fall Guys", "Hades", "Celeste"]);
}

#[test]
fn a_problem_stays_away_once_it_was_read() {
    let mut worker = Worker::new();
    worker.seen.status.problems = vec!["no Bluetooth".into()];
    worker.seen.problem = worker.problem();
    assert_eq!(worker.seen.problem, "no Bluetooth");
    worker.carry_out(Task::ForgetProblem).unwrap();
    assert_eq!(worker.problem(), "");
    // It counts as new if it went away in between.
    worker.seen.status.problems.clear();
    assert_eq!(worker.problem(), "");
    worker.seen.status.problems = vec!["no Bluetooth".into()];
    assert_eq!(worker.problem(), "no Bluetooth");
}

#[test]
fn only_the_latest_news_wait() {
    let news = News::default();
    let seen = |problem: &str| Seen {
        problem: problem.into(),
        ..Seen::default()
    };
    assert_eq!(news.replace(Some(seen("old"))), None);
    assert_eq!(news.clone().replace(Some(seen("new"))), Some(seen("old")));
    assert_eq!(news.replace(None), Some(seen("new")));
    assert_eq!(news.replace(None), None);
}
