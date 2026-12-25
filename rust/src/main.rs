//! Reports browser APIs that turn strings into code, markup or navigation.
use tsqr::console::{Options, Rules, run};
use tsqr::{Engine, Host};

struct SafetyWeb;

impl Rules for SafetyWeb {
    fn engine<H: Host>(&self, _: &Options) -> Result<Engine<H>, String> {
        Ok(safety_web::engine())
    }
}

fn main() {
    run(SafetyWeb, &[])
}
