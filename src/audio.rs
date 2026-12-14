use raylib_sys as rl;
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Confirm,
    Jump,
    Glide,
    Land,
    Take,
    Blow,
    Pickup,
    Flip,
    Splash,
    Dash,
    Bell(usize),
    Finale([usize; 3]),
}

use Cue::*;

const CUES: [Cue; 19] = [
    Confirm,
    Jump,
    Glide,
    Land,
    Take,
    Blow,
    Pickup,
    Flip,
    Splash,
    Dash,
    Bell(0),
    Bell(1),
    Bell(2),
    Finale([0, 1, 2]),
    Finale([0, 2, 1]),
    Finale([1, 0, 2]),
    Finale([1, 2, 0]),
    Finale([2, 0, 1]),
    Finale([2, 1, 0]),
];

impl Cue {
    fn bit(self) -> u32 {
        CUES.iter()
            .position(|&candidate| candidate == self)
            .map_or(0, |index| 1 << index)
    }
}

const RATE: u32 = 24_000;
const TICK: u32 = RATE * 245 / 1000;
const BELLS: [u8; 4] = [62, 66, 69, 74];
const PAUSED: u8 = 8;
const MUTED: u8 = 16;
const STOPPING: u8 = 254;
const FREE: u8 = 255;
static MODE: AtomicU8 = AtomicU8::new(FREE);
static EVENTS: AtomicU32 = AtomicU32::new(0);
static MIXER: Mutex<Option<Mixer>> = Mutex::new(None);
#[cfg(not(target_os = "emscripten"))]
static MIXED_FRAMES: AtomicU32 = AtomicU32::new(0);

#[cfg(not(target_arch = "wasm32"))]
type Output = std::thread::JoinHandle<()>;
#[cfg(target_arch = "wasm32")]
type Output = Device;

pub struct Music {
    owner: bool,
    waiting: bool,
    output: Option<Output>,
}

impl Default for Music {
    fn default() -> Self {
        Self::new()
    }
}

impl Music {
    #[cfg(not(target_os = "emscripten"))]
    pub fn mixed_frames(&self) -> u32 {
        MIXED_FRAMES.load(Ordering::Relaxed)
    }

    pub fn new() -> Self {
        let owner = MODE
            .compare_exchange(FREE, 0, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok();
        let mut music = Self {
            owner,
            waiting: owner,
            output: None,
        };
        music.start_if_ready();
        music
    }

    fn start_if_ready(&mut self) {
        if !self.waiting || !unsafe { rl::IsWindowReady() } {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let input = EVENTS.load(Ordering::Relaxed) & Confirm.bit() != 0
                || unsafe {
                    rl::GetTouchPointCount() > 0
                        || rl::GetGamepadButtonPressed() > 0
                        || (0..3).any(|button| rl::IsMouseButtonDown(button))
                        || (32..=348).any(|key| rl::IsKeyDown(key))
                };
            if !input {
                return;
            }
            self.output = Device::open();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.output = std::thread::Builder::new()
                .spawn(|| {
                    if let Some(_device) = Device::open() {
                        while MODE.load(Ordering::Acquire) != STOPPING {
                            std::thread::park();
                        }
                    }
                })
                .ok();
        }
        self.waiting = false;
    }

    pub fn update(&mut self, region: usize, paused: bool, enabled: bool) {
        if self.owner {
            let flags = (paused as u8 * PAUSED) | (!enabled as u8 * MUTED);
            MODE.store(region.min(5) as u8 | flags, Ordering::Release);
            if enabled && self.waiting {
                self.start_if_ready();
            }
        }
    }

    pub fn play(&mut self, cue: Cue) {
        if !self.owner || (MODE.load(Ordering::Relaxed) & MUTED != 0 && !matches!(cue, Finale(_))) {
            return;
        }
        EVENTS.fetch_or(cue.bit(), Ordering::Release);
    }
}

impl Drop for Music {
    fn drop(&mut self) {
        if self.owner {
            MODE.store(STOPPING, Ordering::Release);
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(worker) = self.output.take() {
                worker.thread().unpark();
                let _ = worker.join();
            }
            #[cfg(target_arch = "wasm32")]
            drop(self.output.take());
            EVENTS.store(0, Ordering::Relaxed);
            MODE.store(FREE, Ordering::Release);
        }
    }
}

struct Device {
    stream: rl::AudioStream,
    owns_device: bool,
}

impl Device {
    fn open() -> Option<Self> {
        unsafe {
            let owns_device = !rl::IsAudioDeviceReady();
            if owns_device {
                rl::InitAudioDevice();
                if !rl::IsAudioDeviceReady() {
                    return None;
                }
            }
            let stream = rl::LoadAudioStream(RATE, 32, 2);
            let device = Self {
                stream,
                owns_device,
            };
            if !rl::IsAudioStreamValid(stream) {
                return None;
            }
            *MIXER.lock().ok()? = Some(Mixer::new());
            rl::SetAudioStreamCallback(stream, Some(render));
            rl::PlayAudioStream(stream);
            Some(device)
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            if rl::IsAudioStreamValid(self.stream) {
                rl::UnloadAudioStream(self.stream);
            }
            if self.owns_device {
                rl::CloseAudioDevice();
            }
        }
        if let Ok(mut mixer) = MIXER.lock() {
            *mixer = None;
        }
    }
}

type Stereo = [f32; 2];

unsafe extern "C" fn render(buffer: *mut std::ffi::c_void, frames: u32) {
    let mut guard = MIXER.try_lock().ok();
    let Some(mixer) = guard.as_deref_mut().and_then(Option::as_mut) else {
        unsafe { buffer.write_bytes(0, frames as usize * size_of::<Stereo>()) };
        return;
    };
    let events = EVENTS.swap(0, Ordering::Acquire);
    mixer.control(MODE.load(Ordering::Acquire), events);
    let output = buffer.cast::<Stereo>();
    for frame in 0..frames as usize {
        unsafe { output.add(frame).write_unaligned(mixer.sample()) };
    }
    #[cfg(not(target_os = "emscripten"))]
    MIXED_FRAMES.fetch_add(frames, Ordering::Relaxed);
}

fn pitch(key: u8) -> f32 {
    440.0 * ((key as f32 - 69.0) / 12.0).exp2()
}

fn sine(turns: f32) -> f32 {
    let phase = turns - (turns + 0.5).floor();
    let curve = phase * (8.0 - 16.0 * phase.abs());
    curve * (0.775 + 0.225 * curve.abs())
}

#[derive(Clone, Copy)]
enum Tone {
    Bass,
    Strings,
    Nylon,
    Flute,
    Wood,
    Glass,
    Bronze,
    Air,
}

use Tone::*;

#[derive(Clone, Copy)]
struct Voice {
    tone: Tone,
    age: i32,
    duration: i32,
    frequency: f32,
    sweep: f32,
    gain: Stereo,
    filter: f32,
}

impl Voice {
    fn new(tone: Tone, frequency: f32, seconds: f32, gain: f32, pan: f32) -> Self {
        Self {
            tone,
            age: 0,
            duration: (seconds * RATE as f32) as i32,
            frequency,
            sweep: 0.0,
            gain: [gain * (1.0 - pan), gain * (1.0 + pan)],
            filter: 0.0,
        }
    }

    fn to(mut self, frequency: f32) -> Self {
        self.sweep = frequency - self.frequency;
        self
    }

    fn after(mut self, seconds: f32) -> Self {
        self.age = -(seconds * RATE as f32) as i32;
        self
    }

    fn sample(&mut self, noise: f32) -> f32 {
        let age = self.age;
        self.age += 1;
        if age < 0 {
            return 0.0;
        }
        let time = age as f32 / RATE as f32;
        let progress = age as f32 / self.duration as f32;
        let tail = 1.0 - progress;
        let decay = tail * tail;
        let phase = time * (self.frequency + 0.5 * self.sweep * progress);
        let attack = (time * 185.0).min(1.0);
        match self.tone {
            Bass => {
                (time * 40.0).min(1.0)
                    * tail
                    * (sine(phase) + 0.36 * sine(phase * 2.0) + 0.14 * decay * sine(phase * 3.0))
            }
            Strings => {
                let bow = sine(0.5 * progress);
                bow * (0.55 * sine(phase) + 0.45 * sine(1.003 * phase) + 0.14 * sine(phase * 2.0))
            }
            Nylon => {
                let pick = decay * (0.32 * sine(phase * 2.001) + 0.18 * sine(phase * 3.004));
                attack * decay * (sine(phase) + pick + 0.05 * decay * sine(phase * 5.01))
            }
            Flute => {
                let breath = (time * 16.0).min(1.0) * (tail * 3.5).min(1.0);
                let note = phase + 0.034 * sine(time * 4.8) * progress;
                breath
                    * (sine(note)
                        + 0.13 * sine(note * 2.0)
                        + 0.07 * sine(note * 3.0)
                        + 0.012 * noise)
            }
            Wood => {
                let knock = 0.3 * decay * sine(2.72 * phase) + 0.12 * decay * sine(4.13 * phase);
                attack * decay * tail * (sine(phase) + knock)
            }
            Glass => {
                attack
                    * decay
                    * (sine(phase) + 0.22 * sine(2.006 * phase) + 0.1 * sine(4.02 * phase))
            }
            Bronze => {
                let rim = 0.27 * sine(2.009 * phase)
                    + 0.15 * sine(3.91 * phase)
                    + 0.08 * sine(5.43 * phase);
                let body = sine(phase) + 0.17 * sine(phase * 1.003);
                (time * 120.0).min(1.0) * decay * tail * (body + decay * rim)
            }
            Air => {
                let cutoff = self.frequency + self.sweep * progress;
                self.filter += (noise - self.filter) * (cutoff * 5.0 / RATE as f32);
                (time * 42.0).min(1.0) * tail * self.filter
            }
        }
    }
}

struct Bank<const SIZE: usize>([Option<Voice>; SIZE]);

impl<const SIZE: usize> Bank<SIZE> {
    fn add(&mut self, voice: Voice) {
        if let Some(slot) = self.0.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(voice);
        }
    }

    fn mix(&mut self, noise: f32) -> Stereo {
        let mut out = [0.0; 2];
        for slot in &mut self.0 {
            if let Some(voice) = slot {
                let sample = voice.sample(noise);
                out[0] += sample * voice.gain[0];
                out[1] += sample * voice.gain[1];
                if voice.age >= voice.duration {
                    *slot = None;
                }
            }
        }
        out
    }
}

struct Shore {
    seed: u32,
    sea: f32,
    foam: f32,
    breeze: f32,
}

impl Shore {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as i32 as f32 / i32::MAX as f32
    }

    fn wash(&mut self, noise: f32, swell: f32, spray: f32) -> f32 {
        self.sea += 0.055 * (noise - self.sea);
        self.foam += 0.28 * (noise - self.foam);
        self.breeze += 0.009 * (noise - self.breeze);
        (self.sea - self.breeze) * (0.019 + 0.058 * swell)
            + (self.foam - self.sea) * (0.004 + 0.017 * spray)
    }
}

struct Echo {
    taps: Box<[Stereo]>,
    cursor: usize,
    low: Stereo,
}

impl Echo {
    fn new() -> Self {
        Self {
            taps: vec![[0.0; 2]; TICK as usize].into_boxed_slice(),
            cursor: 0,
            low: [0.0; 2],
        }
    }

    fn send(&mut self, dry: Stereo) -> Stereo {
        let length = self.taps.len();
        let early = self.taps[(self.cursor + length / 3) % length];
        let late = self.taps[self.cursor];
        for channel in 0..2 {
            let wet = early[channel] * 0.39 + late[1 - channel] * 0.61;
            self.low[channel] += 0.36 * (wet - self.low[channel]);
            self.taps[self.cursor][channel] = dry[channel] * 0.29 + self.low[channel] * 0.46;
        }
        self.cursor = (self.cursor + 1) % length;
        self.low
    }
}

type Chord = [u8; 5];
type Bar = (Chord, [u8; 12]);

const D9: Chord = [38, 54, 57, 62, 64];
const DF: Chord = [42, 54, 57, 62, 66];
const GM: Chord = [43, 55, 59, 62, 69];
const G6: Chord = [43, 55, 59, 62, 64];
const BM: Chord = [47, 54, 57, 62, 66];
const EM: Chord = [40, 55, 59, 62, 66];
const AM: Chord = [45, 52, 57, 61, 64];
const AC: Chord = [49, 52, 57, 64, 69];
const SUS: Chord = [45, 52, 55, 62, 64];

const PHRASES: [[Bar; 4]; 8] = [
    [
        (D9, [0, 0, 66, 69, 0, 0, 74, 0, 0, 0, 73, 0]),
        (AC, [69, 0, 0, 0, 64, 0, 0, 0, 0, 66, 69, 0]),
        (BM, [71, 0, 0, 74, 0, 0, 78, 0, 76, 0, 74, 0]),
        (G6, [71, 0, 69, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    ],
    [
        (DF, [62, 0, 0, 66, 69, 0, 0, 66, 0, 62, 0, 0]),
        (GM, [0, 0, 59, 62, 0, 0, 67, 0, 0, 69, 0, 0]),
        (EM, [71, 0, 0, 67, 0, 66, 64, 0, 0, 0, 62, 0]),
        (AM, [61, 0, 0, 64, 0, 0, 69, 0, 0, 0, 0, 0]),
    ],
    [
        (BM, [78, 0, 76, 74, 0, 0, 71, 0, 0, 0, 0, 0]),
        (G6, [0, 0, 0, 76, 74, 0, 71, 0, 67, 0, 0, 0]),
        (D9, [69, 0, 0, 0, 66, 0, 64, 0, 0, 62, 0, 0]),
        (SUS, [0, 0, 64, 0, 0, 0, 69, 0, 74, 0, 0, 0]),
    ],
    [
        (GM, [0, 69, 0, 71, 0, 74, 0, 0, 0, 69, 0, 0]),
        (DF, [0, 66, 0, 69, 0, 0, 64, 0, 0, 0, 62, 0]),
        (EM, [64, 0, 0, 0, 67, 0, 0, 71, 0, 74, 0, 0]),
        (AM, [0, 0, 73, 0, 0, 69, 0, 0, 0, 0, 0, 0]),
    ],
    [
        (EM, [59, 0, 0, 0, 0, 0, 64, 0, 0, 0, 66, 0]),
        (DF, [69, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        (GM, [0, 0, 67, 0, 0, 0, 71, 0, 0, 0, 74, 0]),
        (SUS, [76, 0, 0, 0, 0, 0, 0, 0, 74, 0, 0, 0]),
    ],
    [
        (D9, [62, 0, 66, 0, 69, 0, 74, 0, 0, 0, 0, 0]),
        (GM, [0, 0, 71, 0, 0, 0, 79, 0, 78, 0, 74, 0]),
        (BM, [76, 0, 0, 0, 74, 0, 71, 0, 0, 69, 0, 0]),
        (D9, [66, 0, 0, 0, 64, 0, 62, 0, 0, 0, 0, 0]),
    ],
    [
        (G6, [0, 0, 0, 0, 0, 0, 62, 0, 64, 0, 67, 0]),
        (AM, [69, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        (DF, [0, 0, 0, 0, 0, 0, 66, 0, 69, 0, 74, 0]),
        (BM, [73, 0, 0, 71, 0, 0, 0, 0, 0, 0, 0, 0]),
    ],
    [
        (EM, [71, 0, 69, 0, 67, 0, 0, 0, 66, 0, 0, 0]),
        (SUS, [64, 0, 0, 69, 0, 0, 0, 0, 0, 0, 0, 0]),
        (G6, [0, 0, 59, 0, 62, 0, 67, 0, 0, 0, 66, 0]),
        (D9, [64, 0, 0, 0, 62, 0, 0, 0, 0, 0, 0, 0]),
    ],
];

const FORM: [[usize; 8]; 6] = [
    [0, 6, 3, 7, 0, 2, 4, 7],
    [1, 3, 6, 0, 1, 7, 2, 6],
    [2, 4, 0, 6, 2, 7, 3, 4],
    [3, 0, 1, 7, 3, 6, 2, 0],
    [4, 2, 6, 7, 4, 0, 6, 2],
    [5, 0, 6, 5, 2, 3, 5, 7],
];
const PICKING: [[usize; 12]; 6] = [
    [1, 0, 2, 0, 3, 0, 4, 0, 0, 2, 0, 0],
    [1, 0, 3, 2, 0, 0, 1, 0, 4, 2, 0, 0],
    [0, 0, 4, 3, 2, 0, 0, 0, 3, 2, 1, 0],
    [0, 2, 0, 3, 0, 0, 1, 0, 0, 4, 0, 2],
    [1, 0, 0, 0, 0, 0, 3, 0, 0, 0, 4, 0],
    [1, 0, 2, 0, 3, 0, 4, 0, 3, 0, 2, 0],
];

struct Score {
    region: usize,
    beat: usize,
    bars: [usize; 6],
    countdown: u32,
    motif: [u8; 4],
    notes: Bank<16>,
}

impl Score {
    fn tick(&mut self, region: usize) {
        let beat = self.beat;
        if beat == 0 {
            self.region = region;
        }
        let bar = self.bars[self.region];
        let section = (bar / 4) % 8;
        let phrase = FORM[self.region][section];
        let (chord, mut melody) = PHRASES[phrase][bar % 4];
        let reprise = phrase == 5 && bar.is_multiple_of(4);
        if reprise {
            for (index, key) in self.motif.iter().enumerate() {
                melody[index * 2] = *key;
            }
        }
        let sparse = (section + bar / 32) % 4 == 2;
        let answer = (section + bar / 32) % 3 == 1;
        if beat == 0 {
            self.notes
                .add(Voice::new(Bass, pitch(chord[0]), 2.85, 0.055, 0.0));
            for (index, pan) in [(1, -0.36), (3, 0.36)] {
                let gain = if reprise {
                    0.015
                } else if self.region >= 4 {
                    0.033
                } else {
                    0.023
                };
                self.notes
                    .add(Voice::new(Strings, pitch(chord[index]), 3.6, gain, pan));
            }
        }
        if beat == 6 && !sparse && (bar % 2 == 1 || self.region == 1 || self.region == 3) {
            self.notes
                .add(Voice::new(Bass, pitch(chord[0] + 7), 1.26, 0.029, 0.05));
        }
        let string = PICKING[self.region][beat];
        if string != 0 && (beat >= 6 || !(sparse || reprise)) {
            let position = if beat < 6 { -0.32 } else { 0.31 };
            let key = chord[string] + if answer && beat >= 6 { 12 } else { 0 };
            let tone = [Nylon, Wood, Glass, Nylon, Glass, Nylon][self.region];
            let gain = if beat.is_multiple_of(3) { 0.039 } else { 0.028 };
            let lag = if beat % 2 == 1 { 0.016 } else { 0.0 };
            self.notes
                .add(Voice::new(tone, pitch(key), 1.14, gain, position).after(lag));
        }
        let key = melody[beat];
        if key != 0 && (reprise || !sparse || bar % 4 != 3) {
            let lead = if answer && !reprise {
                Nylon
            } else {
                [Flute, Nylon, Glass, Wood, Flute, Flute][self.region]
            };
            let gap = melody[beat + 1..].iter().position(|&next| next != 0);
            let ticks = gap.map_or(12 - beat, |rests| rests + 1).min(6);
            let length = ticks as f32 * TICK as f32 / RATE as f32;
            let (duration, gain) = match lead {
                Flute => (length + 0.025, if reprise { 0.059 } else { 0.042 }),
                Wood => (length + 0.55, 0.081),
                _ => (length + 0.72, 0.066),
            };
            let accent = match beat {
                0 | 6 => 1.04,
                3 | 9 => 0.94,
                _ if ticks == 1 => 0.83,
                _ => 1.0,
            };
            let pan = if bar.is_multiple_of(2) { 0.12 } else { -0.1 };
            self.notes
                .add(Voice::new(lead, pitch(key), duration, gain * accent, pan));
            if reprise || (self.region == 5 && beat == 0) {
                self.notes
                    .add(Voice::new(Glass, pitch(key + 12), 1.48, 0.024, -0.25));
            }
        }
        self.beat = (beat + 1) % 12;
        if self.beat == 0 {
            self.bars[self.region] = (bar + 1) % (32 * 12);
        }
        self.countdown = TICK;
    }
}

struct Mixer {
    mode: u8,
    clock: u32,
    last: [u32; CUES.len()],
    volume: f32,
    backing: f32,
    duck: u32,
    score: Score,
    effects: Bank<16>,
    bells: Bank<6>,
    shore: [Shore; 2],
    echo: Echo,
}

impl Mixer {
    fn new() -> Self {
        Self {
            mode: 0,
            clock: 0,
            last: [u32::MAX - RATE; CUES.len()],
            volume: 0.0,
            backing: 1.0,
            duck: 0,
            score: Score {
                region: 0,
                beat: 0,
                bars: [0; 6],
                countdown: 0,
                motif: BELLS,
                notes: Bank([None; 16]),
            },
            effects: Bank([None; 16]),
            bells: Bank([None; 6]),
            shore: [0x9183_4117, 0x152e_375b].map(|seed| Shore {
                seed,
                sea: 0.0,
                foam: 0.0,
                breeze: 0.0,
            }),
            echo: Echo::new(),
        }
    }

    fn control(&mut self, mode: u8, mut events: u32) {
        if mode >= STOPPING {
            self.mode = MUTED;
            self.volume = 0.0;
            return;
        }
        self.mode = mode;
        while events != 0 {
            let index = events.trailing_zeros() as usize;
            events &= events - 1;
            let cue = CUES[index];
            if let Finale(order) = cue {
                self.score.motif = [BELLS[order[0]], BELLS[order[1]], BELLS[order[2]], BELLS[3]];
                self.score.bars[5] = 0;
            }
            let cooldown = match cue {
                Bell(_) => RATE / 3,
                Finale(_) => RATE,
                Land | Glide => RATE / 5,
                _ => RATE / 12,
            };
            if mode & MUTED == 0 && self.clock.wrapping_sub(self.last[index]) >= cooldown {
                self.last[index] = self.clock;
                self.trigger(cue);
            }
        }
    }

    fn ring(&mut self, id: usize, offset: u32) {
        let duration = [1.72, 1.38, 0.66, 2.95][id];
        let gain = [0.235, 0.216, 0.205, 0.23][id];
        let pan = [-0.12, 0.11, 0.05, 0.0][id];
        let mut bell = Voice::new(Bronze, pitch(BELLS[id]), duration, gain, pan);
        bell.age = -(offset as i32);
        self.bells.add(bell);
        if id == 3 {
            let mut hum = Voice::new(Strings, pitch(50), 3.0, 0.068, 0.0);
            hum.age = bell.age;
            self.bells.add(hum);
        }
    }

    fn trigger(&mut self, cue: Cue) {
        let color = 1.0 + self.shore[0].noise() * 0.045;
        let effects = &mut self.effects;
        match cue {
            Confirm => {
                effects.add(Voice::new(Wood, 587.33, 0.19, 0.11, -0.1));
                effects.add(Voice::new(Glass, 880.0, 0.25, 0.072, 0.1).after(0.059));
            }
            Jump => {
                effects.add(Voice::new(Wood, 235.0 * color, 0.21, 0.122, 0.0).to(530.0));
                effects.add(Voice::new(Air, 870.0, 0.14, 0.083, 0.09).to(2400.0));
            }
            Glide => {
                effects.add(Voice::new(Air, 2550.0, 0.24, 0.1, -0.28).to(570.0));
                effects.add(
                    Voice::new(Air, 370.0, 0.88, 0.126, 0.25)
                        .to(1660.0)
                        .after(0.052),
                );
                effects.add(Voice::new(Strings, 440.0, 0.79, 0.03, 0.0).to(495.0));
            }
            Land => {
                effects.add(Voice::new(Wood, 185.0 * color, 0.154, 0.135, 0.02).to(67.0));
                effects.add(Voice::new(Air, 1230.0, 0.095, 0.145, -0.13).to(320.0));
            }
            Take => {
                effects.add(Voice::new(Air, 330.0, 0.4, 0.156, -0.14).to(2800.0));
                effects.add(Voice::new(Strings, 271.0, 0.32, 0.074, 0.1).to(784.0));
                effects.add(Voice::new(Glass, 739.99, 0.38, 0.09, 0.0).after(0.27));
            }
            Blow => {
                effects.add(Voice::new(Wood, 495.0, 0.132, 0.15, 0.0).to(158.0));
                effects.add(Voice::new(Air, 2750.0, 0.69, 0.156, 0.15).to(180.0));
                effects.add(Voice::new(Strings, 392.0, 0.56, 0.055, -0.2).to(195.0));
            }
            Pickup => {
                for (step, key) in [69, 76, 83].into_iter().enumerate() {
                    let pan = step as f32 * 0.17 - 0.17;
                    effects.add(
                        Voice::new(Glass, pitch(key), 0.65, 0.107, pan).after(step as f32 * 0.086),
                    );
                }
            }
            Flip => {
                effects.add(Voice::new(Wood, 418.0 * color, 0.2, 0.145, -0.13).to(146.0));
                effects.add(
                    Voice::new(Wood, 266.0, 0.246, 0.141, 0.17)
                        .to(95.0)
                        .after(0.102),
                );
            }
            Splash => {
                effects.add(Voice::new(Air, 3370.0, 0.53, 0.174, -0.14).to(410.0));
                effects.add(Voice::new(Wood, 211.0, 0.25, 0.174, 0.04).to(60.0));
                for (delay, note) in [(0.127, 380.0), (0.213, 562.0), (0.29, 710.0)] {
                    effects.add(
                        Voice::new(Glass, note, 0.107, 0.055, 0.28)
                            .to(note * 1.62)
                            .after(delay),
                    );
                }
            }
            Dash => {
                effects.add(Voice::new(Air, 3240.0, 0.214, 0.169, 0.23).to(300.0));
                effects.add(Voice::new(Wood, 321.0 * color, 0.205, 0.093, -0.21).to(75.0));
            }
            Bell(id) => {
                self.duck = RATE;
                self.ring(id, 0);
            }
            Finale(order) => {
                self.duck = 11 * TICK;
                self.score.countdown = 12 * TICK;
                self.score.beat = 0;
                self.bells.0.fill(None);
                for (step, id) in order.into_iter().chain([3]).enumerate() {
                    self.ring(id, step as u32 * 2 * TICK);
                }
            }
        }
    }

    fn sample(&mut self) -> Stereo {
        if self.mode & MUTED != 0 {
            if self.volume == 0.0 {
                return [0.0; 2];
            }
            self.volume = (self.volume - 0.0025).max(0.0);
            if self.volume == 0.0 {
                self.effects.0.fill(None);
                self.bells.0.fill(None);
                self.duck = 0;
                self.last.fill(self.clock.wrapping_sub(RATE));
                if self.score.countdown > TICK {
                    self.score.countdown = 0;
                }
                self.echo.taps.fill([0.0; 2]);
                self.echo.low = [0.0; 2];
            }
        } else {
            self.volume = (self.volume + 0.0015).min(1.0);
        }
        let region = (self.mode & 7) as usize;
        if self.score.countdown == 0 {
            self.score.tick(region);
        }
        self.score.countdown -= 1;
        let target = if self.mode & PAUSED != 0 {
            0.24
        } else if self.duck != 0 {
            0.33
        } else {
            1.0
        };
        let speed = if target < self.backing {
            0.0018
        } else {
            0.00015
        };
        self.backing += (target - self.backing) * speed;
        self.duck = self.duck.saturating_sub(1);
        self.clock = self.clock.wrapping_add(1);

        let time = (self.clock % (RATE * 180)) as f32 / RATE as f32;
        let wind = sine(time / 12.0 + 0.14 * sine(time / 20.0));
        let crest = 0.5 + 0.5 * sine(time / 7.5 + 0.18 * wind);
        let swell = crest * crest * [0.88, 0.36, 0.68, 1.3, 0.42, 1.0][region];
        let spray = if region == 2 { 1.0 } else { swell * crest };
        let left = self.shore[0].noise();
        let right = self.shore[1].noise();
        let sea = [
            self.shore[0].wash(left, swell, spray),
            self.shore[1].wash(right, swell, spray),
        ];
        let music = self.score.notes.mix(left);
        let effects = self.effects.mix(right);
        let bells = self.bells.mix(left);
        let dry = [
            music[0] * self.backing + effects[0] + bells[0],
            music[1] * self.backing + effects[1] + bells[1],
        ];
        let echo = self.echo.send(dry);
        let mut out = [0.0; 2];
        for channel in 0..2 {
            let mixed = dry[channel] + echo[channel] + sea[channel] * self.backing;
            out[channel] = self.volume * mixed / (1.0 + 0.38 * mixed * mixed);
        }
        out
    }
}
