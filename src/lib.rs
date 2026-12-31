//! Uses controllers of the Nintendo Switch 2 as gamepads.
//!
//! `padguin` is the program, and `padguin-window` shows it on the desktop.

#![deny(unsafe_code)]

mod bluetooth;
pub mod cemuhook;
pub mod commands;
pub mod config;
pub mod control;
mod controller;
mod event;
pub mod gamepad;
mod games;
pub mod grip;
mod helper;
pub mod layout;
pub mod mouse;
pub mod named;
mod pace;
pub mod percent;
mod players;
pub mod profile;
pub mod protocol;
mod radio;
pub mod remap;
pub mod request;
mod screen;
pub mod service;
pub mod settings;
pub mod status;
mod stopwatch;
mod uinput;
mod usb;
mod watch;
