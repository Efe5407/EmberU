use crate::api::Streams;
use anyhow::{Context, Result, ensure};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use eframe::egui::{self, ColorImage};
use ff::{codec, format, frame, media::Type, software};
use ffmpeg_next as ff;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread,
    time::Duration,
};

struct State {
    samples: VecDeque<(f32, f32)>,
    clock: f64,
    volume: f32,
    paused: bool,
    ready: bool,
    finished: bool,
    frame: Option<ColorImage>,
    error: Option<String>,
    duration: f64,
}
struct Shared {
    state: Mutex<State>,
    stop: AtomicBool,
    ctx: egui::Context,
}
impl Shared {
    fn fail(&self, e: String) {
        if !self.stop.swap(true, Relaxed) {
            self.state.lock().unwrap().error = Some(e);
            self.ctx.request_repaint()
        }
    }
}
pub struct Player(Arc<Shared>);
impl Drop for Player {
    fn drop(&mut self) {
        self.0.stop.store(true, Relaxed)
    }
}
impl Player {
    pub fn start(
        ctx: &egui::Context,
        streams: Streams,
        position: f64,
        volume: f32,
        paused: bool,
        duration: f64,
    ) -> Self {
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            ctx: ctx.clone(),
            state: Mutex::new(State {
                samples: VecDeque::with_capacity(8192),
                clock: position,
                volume,
                paused,
                frame: None,
                ready: false,
                finished: false,
                error: None,
                duration,
            }),
        });
        for kind in [Type::Audio, Type::Video] {
            let sh = shared.clone();
            let url = if kind == Type::Video {
                streams.video.clone()
            } else {
                streams
                    .audio
                    .clone()
                    .unwrap_or_else(|| streams.video.clone())
            };
            thread::spawn(move || {
                if let Err(e) = decode(&sh, &url, kind, position) {
                    sh.fail(format!("{kind:?} · {e:#}"))
                }
            });
        }
        Self(shared)
    }
    pub fn poll(
        &self,
        paused: bool,
        volume: f32,
    ) -> (f64, f64, Option<ColorImage>, Option<String>, bool) {
        let mut st = self.0.state.lock().unwrap();
        st.paused = paused;
        st.volume = volume;
        (
            st.clock,
            st.duration,
            st.frame.take(),
            st.error.take(),
            st.finished,
        )
    }
}
fn nap() {
    thread::sleep(Duration::from_millis(3))
}
fn decode(sh: &Arc<Shared>, url: &str, kind: Type, start: f64) -> Result<()> {
    ff::init()?;
    let weak = Arc::downgrade(sh);
    let mut opts = ff::Dictionary::new();
    opts.set("rw_timeout", "12000000");
    opts.set("protocol_whitelist", "https,tls,tcp,file,crypto");
    let mut input = format::input_with_interrupt_and_dictionary(
        url,
        move || weak.upgrade().is_none_or(|s| s.stop.load(Relaxed)),
        opts,
    )
    .context("opening media")?;
    let stream = input.streams().best(kind).context("missing stream")?;
    let index = stream.index();
    let tb = f64::from(stream.time_base());
    let origin = if stream.start_time() == ff::ffi::AV_NOPTS_VALUE {
        0.
    } else {
        stream.start_time() as f64 * tb
    };
    let len = input.duration() as f64 / 1e6;
    if len > 0. {
        let mut st = sh.state.lock().unwrap();
        st.duration = if st.duration > 0. {
            st.duration.min(len)
        } else {
            len
        }
    }
    let decoder = codec::context::Context::from_parameters(stream.parameters())?.decoder();
    if start > 0. {
        input.seek(((start + origin) * 1e6) as i64, ..)?
    }
    if kind == Type::Audio {
        let mut dec = decoder.audio()?;
        let device = cpal::default_host()
            .default_output_device()
            .context("no audio output")?;
        let default = device.default_output_config()?;
        let config = cpal::StreamConfig {
            channels: 2,
            sample_rate: default.sample_rate(),
            buffer_size: cpal::BufferSize::Default,
        };
        let rate = config.sample_rate.0;
        let shared = sh.clone();
        let errors = sh.clone();
        let output = device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                data.fill(0.);
                if shared.stop.load(Relaxed) {
                    return;
                }
                let Ok(mut st) = shared.state.try_lock() else {
                    return;
                };
                if st.paused || !st.ready {
                    return;
                }
                for pair in data.chunks_exact_mut(2) {
                    let Some((l, r)) = st.samples.pop_front() else {
                        break;
                    };
                    pair[0] = l * st.volume;
                    pair[1] = r * st.volume;
                    st.clock += 1. / rate as f64;
                }
            },
            move |e| errors.fail(e.to_string()),
            None,
        )?;
        output.play()?;
        let layout = if dec.channel_layout().is_empty() {
            ff::ChannelLayout::default(dec.channels() as i32)
        } else {
            dec.channel_layout()
        };
        let sample = ff::format::Sample::F32(ff::format::sample::Type::Packed);
        let mut resample = software::resampling::Context::get(
            dec.format(),
            layout,
            dec.rate(),
            sample,
            ff::ChannelLayout::STEREO,
            rate,
        )?;
        let mut frame = frame::Audio::empty();
        let mut first = true;
        loop {
            if sh.stop.load(Relaxed) {
                return Ok(());
            }
            let packet = input
                .packets()
                .find(|(s, _)| s.index() == index)
                .map(|(_, p)| p);
            if let Some(p) = &packet {
                dec.send_packet(p)?
            } else {
                dec.send_eof()?
            }
            while dec.receive_frame(&mut frame).is_ok() {
                let pts = frame
                    .timestamp()
                    .map(|t| t as f64 * tb - origin)
                    .unwrap_or(start);
                if frame.channel_layout().is_empty() {
                    frame.set_channel_layout(layout)
                }
                let count = (frame.samples() * rate as usize / dec.rate() as usize) + 256;
                let mut converted = frame::Audio::new(sample, count, ff::ChannelLayout::STEREO);
                resample.run(&frame, &mut converted)?;
                let skip = ((start - pts).max(0.) * rate as f64).round() as usize;
                if skip >= converted.samples() {
                    continue;
                }
                let samples = &converted.plane::<(f32, f32)>(0)[skip..];
                loop {
                    if sh.stop.load(Relaxed) {
                        return Ok(());
                    }
                    {
                        let mut st = sh.state.lock().unwrap();
                        if st.samples.len() < rate as usize * 120 / 1000 {
                            if first {
                                st.clock = pts.max(start);
                                first = false
                            }
                            st.samples.extend(samples);
                            break;
                        }
                    }
                    nap()
                }
            }
            if packet.is_none() {
                break;
            }
        }
        ensure!(!first, "no audio samples");
        while !sh.stop.load(Relaxed) && !sh.state.lock().unwrap().samples.is_empty() {
            nap()
        }
        sh.state.lock().unwrap().finished = true;
        sh.ctx.request_repaint();
    } else {
        let mut dec = decoder.video()?;
        let (w, h) = (dec.width(), dec.height());
        ensure!(
            w > 0 && h > 0 && w <= 8192 && h <= 8192,
            "invalid frame dimensions"
        );
        let mut scale = software::scaling::context::Context::get(
            dec.format(),
            w,
            h,
            format::Pixel::RGBA,
            w,
            h,
            software::scaling::flag::Flags::BILINEAR,
        )?;
        let mut frame = frame::Video::empty();
        let mut rgba = frame::Video::empty();
        let mut first = true;
        loop {
            if sh.stop.load(Relaxed) {
                return Ok(());
            }
            let packet = input
                .packets()
                .find(|(s, _)| s.index() == index)
                .map(|(_, p)| p);
            if let Some(p) = &packet {
                dec.send_packet(p)?
            } else {
                dec.send_eof()?
            }
            while dec.receive_frame(&mut frame).is_ok() {
                let pts = frame
                    .timestamp()
                    .map(|t| t as f64 * tb - origin)
                    .unwrap_or(start);
                if pts + 0.04 < start {
                    continue;
                }
                let clock = loop {
                    if sh.stop.load(Relaxed) {
                        return Ok(());
                    }
                    {
                        let st = sh.state.lock().unwrap();
                        if st.finished {
                            return Ok(());
                        }
                        if first || (!st.paused && pts <= st.clock + 0.005) {
                            break st.clock;
                        }
                    }
                    nap()
                };
                if !first && pts + 0.08 < clock {
                    continue;
                }
                scale.run(&frame, &mut rgba)?;
                let mut pixels = Vec::with_capacity((w * h) as usize);
                for row in rgba.data(0).chunks(rgba.stride(0)).take(h as usize) {
                    pixels.extend(
                        row[..w as usize * 4]
                            .chunks_exact(4)
                            .map(|p| egui::Color32::from_rgb(p[0], p[1], p[2])),
                    );
                }
                {
                    let mut st = sh.state.lock().unwrap();
                    st.frame = Some(ColorImage::new([w as _, h as _], pixels));
                    st.ready = true;
                }
                first = false;
                sh.ctx.request_repaint();
            }
            if packet.is_none() {
                break;
            }
        }
        ensure!(!first, "no video frames");
    }
    Ok(())
}
