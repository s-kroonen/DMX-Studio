//! Starts the output process; every part lives in the library `output_process`.

use std::error::Error;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use link::{AcceptError, Listener, Secret, secret_folder};
use output_process::args::Args;
use output_process::clients::{Clients, serve};
use output_process::notes::note;
use output_process::output_thread::{OutputThread, Shared};
use output_process::records::Recorder;

fn main() -> ExitCode {
    let Err(error) = run();
    eprintln!("output-process: {error}");
    ExitCode::FAILURE
}

/// Returns only with an error.
fn run() -> Result<std::convert::Infallible, Box<dyn Error>> {
    // nosemgrep: opengrep.rules.open.rust.lang.security.args-os -- E-005
    let args = Args::parse(std::env::args_os().skip(1))?;
    // The port first: a second output process stops here and leaves the secret of the first.
    let listener = Listener::bind(args.port).map_err(|e| format!("port {}: {e}", args.port))?;
    let recorder = Recorder::create(&args.simulator, args.slow_frames)
        .map_err(|e| format!("records file {}: {e}", args.simulator.display()))?;
    let secret = Secret::create(&secret_folder(std::env::var_os)?)?;
    let shared = Arc::new(Shared::default());
    let clients = Arc::new(Clients::default());
    let output = OutputThread::new(recorder, Arc::clone(&shared), Arc::clone(&clients))?;
    let output = thread::Builder::new()
        .name("output".into())
        .spawn(move || output.run())?;
    thread::Builder::new()
        .name("listener".into())
        .spawn(move || listen(&listener, &secret, &shared, &clients))?;
    println!("listening on 127.0.0.1:{}", args.port);
    // Without the output thread nothing is checked or sent: the process ends, and the hosts see
    // it.
    let _ = output.join();
    Err("the output thread ended".into())
}

fn listen(listener: &Listener, secret: &Secret, shared: &Arc<Shared>, clients: &Arc<Clients>) {
    loop {
        match listener.accept(secret) {
            Ok(connection) => {
                if let Err(error) = serve(connection, shared, clients) {
                    note(format!("a client is lost: {error}"));
                }
            }
            Err(error @ AcceptError::Refused(_)) => note(error.to_string()),
            Err(error) => {
                note(error.to_string());
                // Out of files, for example: no use in trying at full speed.
                thread::sleep(Duration::from_millis(100));
            }
        }
    }
}
