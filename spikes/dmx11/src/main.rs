//! Spike DMX-11: option C of ADR 0003 with a simulated DMX4ALL interface (Linux, pseudo terminal).
//!
//! Processes: `device` (simulated interface), `supervisor` (watches the output process), `output`
//! (owns the port, output loop, safety check), `host` (sends requested frames). `run` starts them,
//! injects a failure and measures the time from the failure to `B1` arriving at the interface.
//!
//!   dmx11-spike run [runs]     every failure, `runs` times each (default 10), then the hop run
//!
//! Throwaway code: `expect` and `unwrap` are fine here.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::io::AsRawFd;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serial2::SerialPort;

const HZ: f64 = 44.0;
const SILENCE: Duration = Duration::from_millis(250);
const CHANNELS: usize = 64;
const MSG_LEN: usize = 8 + 1 + CHANNELS;
const LIMIT: u8 = 200; // stand-in for the limits of crates/safety

fn now_ns() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64
}

fn period() -> Duration {
    Duration::from_secs_f64(1.0 / HZ)
}

// ---------------------------------------------------------------- interface protocol

fn read_ack(port: &mut SerialPort) -> bool {
    let deadline = Instant::now() + Duration::from_millis(500);
    let mut buf = [0u8; 64];
    while Instant::now() < deadline {
        match port.read(&mut buf) {
            Ok(n) if buf[..n].contains(&b'G') => return true,
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
            Err(_) => return false,
        }
    }
    false
}

fn open_port(path: &str) -> SerialPort {
    let mut port = SerialPort::open(path, 38400).expect("open port");
    port.set_read_timeout(Duration::from_millis(50)).unwrap();
    port
}

fn blackout(port: &mut SerialPort) -> bool {
    port.write_all(b"B1").is_ok() && read_ack(port)
}

fn block_write(port: &mut SerialPort, start: u16, data: &[u8]) -> bool {
    let mut frame = Vec::with_capacity(4 + data.len());
    frame.extend_from_slice(&[0xFF, (start & 0xFF) as u8, (start >> 8) as u8, data.len() as u8]);
    frame.extend_from_slice(data);
    port.write_all(&frame).is_ok() && read_ack(port)
}

// ---------------------------------------------------------------- device (simulated interface)

fn device() {
    let (mut master, slave) = SerialPort::pair().expect("pseudo terminal pair");
    // The slave side stays open here, so the master never sees "no slave" while the output
    // process and the supervisor open and close the port.
    let path = std::fs::read_link(format!("/proc/self/fd/{}", slave.as_raw_fd())).unwrap();
    master.set_read_timeout(Duration::from_millis(100)).unwrap();
    let mut out = std::io::stdout();
    writeln!(out, "PATH {}", path.display()).unwrap();
    out.flush().unwrap();
    let mut buf: Vec<u8> = Vec::new();
    let mut tmp = [0u8; 1024];
    loop {
        match master.read(&mut tmp) {
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => continue,
            Err(_) => continue,
        }
        loop {
            if buf.is_empty() {
                break;
            }
            if buf[0] == 0xFF {
                if buf.len() < 4 || buf.len() < 4 + buf[3] as usize {
                    break;
                }
                let n = 4 + buf[3] as usize;
                buf.drain(..n);
                master.write_all(b"G").unwrap();
                writeln!(out, "FRAME {}", now_ns()).unwrap();
            } else if buf[0] == b'B' {
                if buf.len() < 2 {
                    break;
                }
                let c = buf[1];
                buf.drain(..2);
                master.write_all(b"G").unwrap();
                if c == b'1' {
                    writeln!(out, "B1 {}", now_ns()).unwrap();
                }
            } else {
                buf.drain(..1);
            }
        }
        out.flush().unwrap();
    }
}

// ---------------------------------------------------------------- output process

struct Requested {
    frame: [u8; CHANNELS],
    last: Option<Instant>,
    lost: bool,
    stuck: bool,
    stop: bool,
    hops_us: Vec<f64>,
}

fn output(port_path: &str, addr: &str) {
    let mut port = open_port(port_path);
    let state = Arc::new(Mutex::new(Requested {
        frame: [0; CHANNELS],
        last: None,
        lost: false,
        stuck: false,
        stop: false,
        hops_us: Vec::new(),
    }));
    let listener = TcpListener::bind(addr).expect("bind");
    {
        let state = state.clone();
        thread::spawn(move || {
            let (mut conn, _) = listener.accept().expect("accept");
            conn.set_nodelay(true).unwrap();
            let mut msg = [0u8; MSG_LEN];
            loop {
                if conn.read_exact(&mut msg).is_err() {
                    state.lock().unwrap().lost = true;
                    return;
                }
                let sent = u64::from_le_bytes(msg[..8].try_into().unwrap());
                let mut s = state.lock().unwrap();
                s.hops_us.push(now_ns().saturating_sub(sent) as f64 / 1000.0);
                s.last = Some(Instant::now());
                match msg[8] {
                    1 => s.stuck = true,
                    2 => s.stop = true,
                    _ => s.frame.copy_from_slice(&msg[9..]),
                }
            }
        });
    }
    let mut heartbeat = std::io::stdout();
    let mut dark = false;
    let mut next = Instant::now();
    let mut late = 0u32;
    let mut ticks = 0u32;
    loop {
        let (frame, go_dark, stuck, stop) = {
            let s = state.lock().unwrap();
            let silent = s.last.is_some_and(|t| t.elapsed() > SILENCE);
            (s.frame, s.lost || silent || s.stop, s.stuck, s.stop)
        };
        if stuck {
            // A deadlock in the output loop: the process lives, the heartbeat stops.
            loop {
                thread::sleep(Duration::from_secs(3600));
            }
        }
        if !dark && go_dark {
            blackout(&mut port);
            dark = true;
            if stop {
                let s = state.lock().unwrap();
                report_hops(&s.hops_us, late, ticks);
            }
        } else if !dark && state.lock().unwrap().last.is_some() {
            // Safety check stand-in: every value within the limit before it reaches the port.
            let checked: Vec<u8> = frame.iter().map(|v| (*v).min(LIMIT)).collect();
            block_write(&mut port, 1, &checked);
        }
        // The heartbeat comes from the loop itself, after the frame is written.
        if heartbeat.write_all(b"h").and_then(|_| heartbeat.flush()).is_err() {
            // Supervisor gone: output stops (safe state), then the process ends.
            blackout(&mut port);
            return;
        }
        ticks += 1;
        next += period();
        let now = Instant::now();
        if now > next {
            late += 1;
            next = now;
        } else {
            thread::sleep(next - now);
        }
    }
}

fn report_hops(hops: &[f64], late: u32, ticks: u32) {
    let mut v = hops.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if v.is_empty() {
        return;
    }
    let p = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    eprintln!(
        "HOP host->output: {} messages, median {:.0} us, p99 {:.0} us, max {:.0} us; output loop: {} ticks, {} late",
        v.len(),
        p(0.5),
        p(0.99),
        v[v.len() - 1],
        ticks,
        late
    );
}

// ---------------------------------------------------------------- supervisor

fn supervisor(port_path: &str, addr: &str) {
    let exe = std::env::current_exe().unwrap();
    let mut child = Command::new(exe)
        .args(["output", port_path, addr])
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn output");
    println!("OUTPUT_PID {}", child.id());
    std::io::stdout().flush().unwrap();
    let last = Arc::new(Mutex::new((Instant::now(), false)));
    {
        let last = last.clone();
        let mut beats = child.stdout.take().unwrap();
        thread::spawn(move || {
            let mut b = [0u8; 64];
            loop {
                match beats.read(&mut b) {
                    Ok(0) | Err(_) => {
                        last.lock().unwrap().1 = true;
                        return;
                    }
                    Ok(_) => last.lock().unwrap().0 = Instant::now(),
                }
            }
        });
    }
    let reason = loop {
        thread::sleep(Duration::from_millis(5));
        let (t, closed) = *last.lock().unwrap();
        if closed {
            break "crash";
        }
        if t.elapsed() > SILENCE {
            break "hang";
        }
    };
    // End the holder of the port and wait until it has exited before opening the port.
    let _ = child.kill();
    let _ = child.wait();
    let mut port = open_port(port_path);
    let _ = port.discard_input_buffer();
    let acked = blackout(&mut port);
    println!("SUPERVISOR_B1 {reason} acked={acked}");
    std::io::stdout().flush().unwrap();
}

// ---------------------------------------------------------------- host

fn host(addr: &str) {
    let mut conn = loop {
        match TcpStream::connect(addr) {
            Ok(c) => break c,
            Err(_) => thread::sleep(Duration::from_millis(10)),
        }
    };
    conn.set_nodelay(true).unwrap();
    let (tx, rx) = mpsc::channel::<u8>();
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            match line.unwrap_or_default().trim() {
                "stuck" => tx.send(1).unwrap(),
                "stop" => tx.send(2).unwrap(),
                _ => {}
            }
        }
    });
    let mut i: u32 = 0;
    let mut next = Instant::now();
    loop {
        let kind = rx.try_recv().unwrap_or(0);
        let mut msg = [0u8; MSG_LEN];
        msg[..8].copy_from_slice(&now_ns().to_le_bytes());
        msg[8] = kind;
        for c in 0..CHANNELS {
            msg[9 + c] = ((i as usize + c) % 256) as u8;
        }
        if conn.write_all(&msg).is_err() {
            return;
        }
        if kind == 2 {
            thread::sleep(Duration::from_millis(200));
            return;
        }
        i = i.wrapping_add(1);
        next += period();
        let now = Instant::now();
        if next > now {
            thread::sleep(next - now);
        }
    }
}

// ---------------------------------------------------------------- orchestrator

struct Rig {
    device: Child,
    supervisor: Child,
    host: Child,
    host_in: ChildStdin,
    output_pid: u32,
    events: Receiver<(String, u64)>,
}

fn lines_to_channel(r: impl Read + Send + 'static) -> Receiver<(String, u64)> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(r).lines().map_while(Result::ok) {
            let mut it = line.splitn(2, ' ');
            let k = it.next().unwrap_or("").to_string();
            let v = it.next().unwrap_or("0").trim().parse().unwrap_or(0);
            if tx.send((k, v)).is_err() {
                return;
            }
        }
    });
    rx
}

fn start(port_no: u16) -> Rig {
    let exe = std::env::current_exe().unwrap();
    let mut device = Command::new(&exe)
        .arg("device")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut dev_out = BufReader::new(device.stdout.take().unwrap());
    let mut line = String::new();
    dev_out.read_line(&mut line).unwrap();
    let path = line.trim().strip_prefix("PATH ").unwrap().to_string();
    let events = lines_to_channel(dev_out.into_inner());
    let addr = format!("127.0.0.1:{port_no}");
    let mut supervisor = Command::new(&exe)
        .args(["supervisor", &path, &addr])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut sup_out = BufReader::new(supervisor.stdout.take().unwrap());
    line.clear();
    sup_out.read_line(&mut line).unwrap();
    let output_pid = line.trim().strip_prefix("OUTPUT_PID ").unwrap().parse().unwrap();
    thread::spawn(move || {
        for l in sup_out.lines().map_while(Result::ok) {
            eprintln!("    {l}");
        }
    });
    let mut host = Command::new(&exe)
        .args(["host", &addr])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let host_in = host.stdin.take().unwrap();
    Rig { device, supervisor, host, host_in, output_pid, events }
}

fn signal(sig: &str, pid: u32) {
    let _ = Command::new("kill").args([sig, &pid.to_string()]).stderr(Stdio::null()).status();
}

fn stop(mut rig: Rig) {
    for pid in [rig.host.id(), rig.output_pid] {
        signal("-CONT", pid);
        signal("-KILL", pid);
    }
    let _ = rig.host.kill();
    let _ = rig.host.wait();
    let _ = rig.supervisor.kill();
    let _ = rig.supervisor.wait();
    let _ = rig.device.kill();
    let _ = rig.device.wait();
}

/// Returns (ms from failure to B1, frames that reached the interface after the B1).
fn one_run(failure: &str, port_no: u16) -> (Option<f64>, usize) {
    let mut rig = start(port_no);
    thread::sleep(Duration::from_millis(1000));
    let frames_before = rig.events.try_iter().filter(|(k, _)| k == "FRAME").count();
    assert!(frames_before > 30, "frames flow before the failure ({frames_before})");
    let t0 = now_ns();
    match failure {
        "host-crash" => {
            let _ = rig.host.kill();
        }
        "host-hang" => signal("-STOP", rig.host.id()),
        "host-stop" => writeln!(rig.host_in, "stop").unwrap(),
        "output-crash" => signal("-KILL", rig.output_pid),
        "output-hang" => signal("-STOP", rig.output_pid),
        "output-loop-stuck" => writeln!(rig.host_in, "stuck").unwrap(),
        _ => panic!("unknown failure"),
    }
    let _ = rig.host_in.flush();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut b1 = None;
    while Instant::now() < deadline && b1.is_none() {
        if let Ok((k, ns)) = rig.events.recv_timeout(Duration::from_millis(50)) {
            if k == "B1" && ns >= t0 {
                b1 = Some((ns - t0) as f64 / 1e6);
            }
        }
    }
    thread::sleep(Duration::from_millis(300));
    let after = rig.events.try_iter().filter(|(k, _)| k == "FRAME").count();
    stop(rig);
    (b1, after)
}

fn run(runs: usize) {
    println!("spike DMX-11, option C, simulated interface (pseudo terminal), {runs} runs per failure");
    println!("silence before a hang counts: {} ms, output loop {HZ} Hz, {CHANNELS} channels", SILENCE.as_millis());
    let mut port_no = 47100;
    for failure in ["host-crash", "host-hang", "host-stop", "output-crash", "output-hang", "output-loop-stuck"] {
        let mut times = Vec::new();
        let mut missing = 0;
        let mut frames_after = 0;
        for _ in 0..runs {
            port_no += 1;
            let (t, after) = one_run(failure, port_no);
            match t {
                Some(ms) => times.push(ms),
                None => missing += 1,
            }
            frames_after += after;
        }
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let fmt: Vec<String> = times.iter().map(|t| format!("{t:.1}")).collect();
        println!(
            "{failure:18} B1 in {}/{runs}; min {:.1} ms, median {:.1} ms, max {:.1} ms; frames after B1: {frames_after}; all: [{}]",
            times.len(),
            times.first().copied().unwrap_or(f64::NAN),
            times.get(times.len() / 2).copied().unwrap_or(f64::NAN),
            times.last().copied().unwrap_or(f64::NAN),
            fmt.join(", ")
        );
        if missing > 0 {
            println!("{failure:18} NO B1 within 3 s in {missing} runs");
        }
    }
    // Hop cost: 10 s of frames at 44 Hz, then a clean stop; the output process prints the stats.
    port_no += 1;
    let mut rig = start(port_no);
    thread::sleep(Duration::from_secs(10));
    writeln!(rig.host_in, "stop").unwrap();
    thread::sleep(Duration::from_millis(500));
    stop(rig);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("device") => device(),
        Some("output") => output(&a[2], &a[3]),
        Some("supervisor") => supervisor(&a[2], &a[3]),
        Some("host") => host(&a[2]),
        Some("run") => run(a.get(2).and_then(|n| n.parse().ok()).unwrap_or(10)),
        _ => eprintln!("usage: dmx11-spike run [runs]"),
    }
}
