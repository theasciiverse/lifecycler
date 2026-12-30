//! The three sounds, played by a thread that holds the sound device only while
//! there is something to hear. Without a device the aquarium is silent.

use std::io::Cursor;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use lewton::inside_ogg::OggStreamReader;

use crate::{log::log, Flags};

/// Sample rate of the sound files.
const RATE: f32 = 48_000.;
/// Seconds the device stays open after a sound.
const LINGER: f32 = 3.;
const MOST_VOICES: usize = 16;

#[derive(Debug, Clone, Copy)]
pub enum Sfx {
    Bubble,
    On,
    Off,
}

const FILES: [&[u8]; 3] = [
    include_bytes!("../assets/bubble.ogg"),
    include_bytes!("../assets/on.ogg"),
    include_bytes!("../assets/off.ogg"),
];

#[derive(Resource)]
pub struct Sound(Option<Mutex<Sender<Sfx>>>);

impl Sound {
    /// `LIFECYCLER_NO_SOUND=1` never opens the sound device.
    pub fn start() -> Self {
        if std::env::var("LIFECYCLER_NO_SOUND").is_ok_and(|value| value != "0") {
            return Self(None);
        }
        let (sender, receiver) = channel();
        let thread = std::thread::Builder::new().name("sound".into());
        Self(match thread.spawn(move || play_all(&receiver)) {
            Ok(_) => Some(Mutex::new(sender)),
            Err(_) => None,
        })
    }

    pub fn play(&self, sfx: Sfx, flags: &Flags) {
        log(format_args!("sound {sfx:?}, muted {}", flags.muted));
        if let (Some(sender), false) = (&self.0, flags.muted) {
            let _ = sender.lock().map(|sender| sender.send(sfx));
        }
    }
}

fn play_all(receiver: &Receiver<Sfx>) {
    let sounds = FILES.map(|file| Arc::<[f32]>::from(decode(file).unwrap_or_default()));
    while let Ok(first) = receiver.recv() {
        let mut mixer = Mixer::default();
        mixer.add(&sounds[first as usize]);
        if let Err(why) = device::play(receiver, &sounds, mixer) {
            log(format_args!("no sound: {why}"));
            // drop what came meanwhile, try again at the next sound
            while receiver.try_recv().is_ok() {}
        }
    }
}

/// Decodes a mono Ogg Vorbis file.
fn decode(file: &[u8]) -> Option<Vec<f32>> {
    let mut reader = OggStreamReader::new(Cursor::new(file)).ok()?;
    let mut samples = Vec::new();
    while let Ok(Some(packet)) = reader.read_dec_packet_itl() {
        samples.extend(packet.iter().map(|&sample| f32::from(sample) / 32768.));
    }
    Some(samples)
}

/// Adds up the sounds that are being played.
#[derive(Default)]
struct Mixer {
    voices: Vec<(Arc<[f32]>, f32)>,
    quiet: f32,
}

impl Mixer {
    fn add(&mut self, sound: &Arc<[f32]>) {
        self.quiet = 0.;
        if self.voices.len() < MOST_VOICES {
            self.voices.push((Arc::clone(sound), 0.));
        }
    }

    /// The next sample for a device of this rate.
    fn next(&mut self, rate: f32) -> f32 {
        if self.voices.is_empty() {
            self.quiet += 1. / rate;
            return 0.;
        }
        let mut sum = 0.;
        self.voices.retain_mut(|(sound, at)| {
            let index = *at as usize;
            let Some(&here) = sound.get(index) else {
                return false;
            };
            let next = sound.get(index + 1).copied().unwrap_or(0.);
            sum += here + (next - here) * at.fract();
            *at += RATE / rate;
            true
        });
        sum.clamp(-1., 1.)
    }

    fn done(&self) -> bool {
        self.quiet > LINGER
    }
}

#[cfg(target_os = "linux")]
mod device {
    use super::*;
    use crate::alsa_out::{Output, CHANNELS, SAMPLE_RATE};
    use std::{thread::sleep, time::Duration};

    pub fn play(
        receiver: &Receiver<Sfx>,
        sounds: &[Arc<[f32]>; 3],
        mut mixer: Mixer,
    ) -> Result<(), String> {
        const FRAMES: usize = 256;
        let mut output = Output::open()?;
        let mut samples = [0i16; FRAMES * CHANNELS];
        while !mixer.done() {
            for sfx in receiver.try_iter() {
                mixer.add(&sounds[sfx as usize]);
            }
            for frame in samples.chunks_mut(CHANNELS) {
                frame.fill((mixer.next(SAMPLE_RATE as f32) * f32::from(i16::MAX)) as i16);
            }
            let mut sent = 0;
            while sent < FRAMES {
                match output.write(&samples[sent * CHANNELS..])? {
                    0 => sleep(Duration::from_millis(4)),
                    frames => sent += frames,
                }
            }
        }
        Ok(())
    }
}

#[cfg(not(target_os = "linux"))]
mod device {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
    use std::{sync::mpsc::RecvTimeoutError, time::Duration};

    pub fn play(
        receiver: &Receiver<Sfx>,
        sounds: &[Arc<[f32]>; 3],
        mixer: Mixer,
    ) -> Result<(), String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no output device")?;
        let supported = device
            .default_output_config()
            .map_err(|error| error.to_string())?;
        let config: StreamConfig = supported.config();
        let mixer = Arc::new(Mutex::new(mixer));
        let stream = match supported.sample_format() {
            SampleFormat::F32 => stream::<f32>(&device, config, &mixer),
            SampleFormat::I16 => stream::<i16>(&device, config, &mixer),
            SampleFormat::U16 => stream::<u16>(&device, config, &mixer),
            SampleFormat::I32 => stream::<i32>(&device, config, &mixer),
            other => Err(format!("sample format {other:?}")),
        }?;
        stream.play().map_err(|error| error.to_string())?;
        loop {
            match receiver.recv_timeout(Duration::from_millis(200)) {
                Ok(sfx) => {
                    if let Ok(mut mixer) = mixer.lock() {
                        mixer.add(&sounds[sfx as usize]);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
                Err(RecvTimeoutError::Timeout) => {}
            }
            if mixer.lock().map_or(true, |mixer| mixer.done()) {
                return Ok(());
            }
        }
    }

    fn stream<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        config: StreamConfig,
        mixer: &Arc<Mutex<Mixer>>,
    ) -> Result<cpal::Stream, String> {
        let channels = usize::from(config.channels.max(1));
        let rate = config.sample_rate as f32;
        let mixer = Arc::clone(mixer);
        device
            .build_output_stream::<T, _, _>(
                config,
                move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                    let mut mixer = mixer.lock().ok();
                    for frame in data.chunks_mut(channels) {
                        let sample = mixer.as_mut().map_or(0., |mixer| mixer.next(rate));
                        frame.fill(T::from_sample(sample));
                    }
                },
                |error| log(format_args!("sound: {error}")),
                None,
            )
            .map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_decode_and_play_to_their_end() {
        for (file, seconds) in FILES.iter().zip([0.1, 0.4, 0.36]) {
            let sound: Arc<[f32]> = decode(file).unwrap().into();
            let length = sound.len() as f32 / RATE;
            assert!((length - seconds).abs() < 0.05, "{length}");
            assert!(sound.iter().any(|sample| sample.abs() > 0.005));
            let mut mixer = Mixer::default();
            mixer.add(&sound);
            let mut samples = 0;
            while !mixer.done() {
                assert!(mixer.next(44_100.).abs() <= 1.);
                samples += 1;
            }
            let expected = (length + LINGER) * 44_100.;
            assert!((samples as f32 - expected).abs() < 200., "{samples}");
        }
    }
}
