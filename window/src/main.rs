//! The window of Padguin: shows who is playing and changes how.
//!
//! It only talks to the running Padguin, so closing it disconnects nobody.

#![deny(unsafe_code)]

mod actions;
mod buttons;
mod file;
mod look;
mod order;
mod outcome;
mod pictures;
mod several;
mod show;
mod worker;

use std::error::Error;

use slint::ComponentHandle;

/// What the build made out of the files in `ui`.
mod ui {
    #![allow(unsafe_code)]
    slint::include_modules!();
}

fn main() -> Result<(), Box<dyn Error>> {
    let app = ui::App::new()?;
    // Desktops use it to find the icon of the window. Slint only takes it from now on.
    slint::set_xdg_app_id("padguin")?;
    look::restore(&app);
    pictures::connect(&app);
    app.global::<ui::Do>()
        .on_includes(|all, one| several::includes(&all, &one));
    app.global::<ui::Do>()
        .on_has(|places, place| places & 1 << place != 0);
    show::prepare(&app);
    let tasks = worker::start(app.as_weak());
    actions::connect(&app, &tasks);
    app.run()?;
    Ok(())
}
