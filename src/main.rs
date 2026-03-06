mod app;
mod data;
mod libs;
mod state;

fn main() {
    if let Err(err) = app::run() {
        eprintln!("Application error: {}", err);
    }
}
