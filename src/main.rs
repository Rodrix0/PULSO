#![windows_subsystem = "windows"]
mod app;
mod energy;
mod engine;
mod integration;
mod monitor;
mod policy;
mod profile;
mod regulator;
mod runtime;
mod store;
mod view;
fn main() {
    if let Err(e) = runtime::run() {
        runtime::report(&e);
    }
}
mod badge;
