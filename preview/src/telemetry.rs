//! Opt-in desktop telemetry. Only event class and timestamps cross this
//! boundary. Present is the return from wgpu, not physical display scanout.
use std::{
    fs::File,
    io::{BufWriter, Write},
    sync::mpsc::{sync_channel, SyncSender},
    thread::JoinHandle,
    time::{Duration, Instant},
};
use winit::event::WindowEvent;

pub(crate) struct Frames {
    start: Instant,
    times: Times,
    output: Option<SyncSender<Sample>>,
    writer: Option<JoinHandle<()>>,
    dropped: u64,
}
#[derive(Default)]
struct Times {
    previous: Option<Instant>,
    input: Option<Instant>,
    pointer: Option<Instant>,
    update: Duration,
}
struct Sample {
    elapsed: u128,
    interval: Option<u128>,
    input: Option<u128>,
    pointer: Option<u128>,
    update: u128,
    render: u128,
    present: u128,
    scene: Scene,
    dropped: u64,
}
pub(crate) struct Scene {
    pub people: usize,
    pub speed: u32,
    pub size: [u32; 2],
    pub focused: bool,
    pub menu: bool,
}
impl Times {
    fn take(&mut self, now: Instant) -> [Option<u128>; 3] {
        [
            self.previous.replace(now),
            self.input.take(),
            self.pointer.take(),
        ]
        .map(|instant| instant.map(|i| now.duration_since(i).as_micros()))
    }
}
impl Sample {
    fn write(self, out: &mut impl Write) -> std::io::Result<()> {
        let opt = |t: Option<u128>| t.map(|v| v.to_string()).unwrap_or_default();
        let Scene {
            people,
            speed,
            size: [width, height],
            focused,
            menu,
        } = self.scene;
        writeln!(
            out,
            "{},{},{},{},{},{},{},{people},{speed},{width},{height},{focused},{menu},{}",
            self.elapsed,
            opt(self.interval),
            opt(self.input),
            opt(self.pointer),
            self.update,
            self.render,
            self.present,
            self.dropped
        )
    }
}
fn writer(file: File, rx: std::sync::mpsc::Receiver<Sample>) -> std::io::Result<()> {
    let mut out = BufWriter::new(file);
    writeln!(out,"elapsed_us,interval_us,input_us,pointer_us,update_us,render_us,present_us,people,speed,width,height,focused,menu,dropped")?;
    out.flush()?;
    let mut last = Instant::now();
    for row in rx {
        row.write(&mut out)?;
        if last.elapsed() >= Duration::from_secs(1) {
            out.flush()?;
            last = Instant::now();
        }
    }
    out.flush()
}
impl Frames {
    pub fn open() -> Option<Self> {
        let path = std::env::var_os("OBSERVER_FRAME_LOG")?;
        let (tx, rx) = sync_channel(1024);
        let worker = File::create_new(path)
            .and_then(|file| {
                std::thread::Builder::new()
                    .name("frame-log".into())
                    .spawn(move || {
                        if let Err(e) = writer(file, rx) {
                            crate::diagnostics::event(format_args!("Frame log write failed {e}"))
                        }
                    })
            })
            .map_err(|e| crate::diagnostics::event(format_args!("Cannot start frame log {e}")))
            .ok()?;
        Some(Self {
            start: Instant::now(),
            times: Times::default(),
            output: Some(tx),
            writer: Some(worker),
            dropped: 0,
        })
    }
    pub fn event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::MouseWheel { .. } => {
                self.times.input.get_or_insert_with(Instant::now);
            }
            WindowEvent::CursorMoved { .. } => {
                self.times.pointer.get_or_insert_with(Instant::now);
            }
            WindowEvent::Focused(_) | WindowEvent::Occluded(_) => self.reset(),
            _ => {}
        }
    }
    pub fn reset(&mut self) {
        self.times = Times::default();
    }
    pub fn update(&mut self, start: Instant) {
        self.times.update += start.elapsed();
    }
    pub fn present(&mut self, render: Instant, submit: Instant, now: Instant, scene: Scene) {
        let [interval, input, pointer] = self.times.take(now);
        let row = Sample {
            elapsed: now.duration_since(self.start).as_micros(),
            interval,
            input,
            pointer,
            update: std::mem::take(&mut self.times.update).as_micros(),
            render: submit.duration_since(render).as_micros(),
            present: now.duration_since(submit).as_micros(),
            scene,
            dropped: self.dropped,
        };
        if self.output.as_ref().unwrap().try_send(row).is_err() {
            self.dropped += 1;
        }
    }
}
impl Drop for Frames {
    fn drop(&mut self) {
        self.output.take();
        if let Some(worker) = self.writer.take() {
            let _ = worker.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_times_consume_input_once_and_exclude_first_interval() {
        let now = Instant::now();
        let mut t = Times::default();
        assert_eq!(t.take(now), [None; 3]);
        t.input.get_or_insert(now + Duration::from_millis(1));
        t.input.get_or_insert(now + Duration::from_millis(2));
        t.pointer = Some(now + Duration::from_millis(9));
        assert_eq!(
            t.take(now + Duration::from_millis(16)),
            [Some(16000), Some(15000), Some(7000)]
        );
        assert_eq!(
            t.take(now + Duration::from_millis(30)),
            [Some(14000), None, None]
        );
    }
    #[test]
    fn frame_csv_preserves_missing_inputs_and_drops() {
        let mut out = Vec::new();
        Sample {
            elapsed: 100,
            interval: None,
            input: None,
            pointer: Some(5),
            update: 7,
            render: 8,
            present: 9,
            scene: Scene {
                people: 2048,
                speed: 12,
                size: [800, 600],
                focused: true,
                menu: false,
            },
            dropped: 3,
        }
        .write(&mut out)
        .unwrap();
        assert_eq!(out, b"100,,,5,7,8,9,2048,12,800,600,true,false,3\n");
    }
}
