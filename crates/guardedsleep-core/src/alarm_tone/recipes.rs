//! The recipe of every tone, and the resolution of a stored id.

use super::AlarmTone;
use super::id::AlarmToneId;
use super::model::{TonePartial, ToneSegment};
use super::segments::{gap, note, note_with_overtone};

fn tone(id: AlarmToneId, soft: Vec<ToneSegment>, alarm: Vec<ToneSegment>) -> AlarmTone {
    AlarmTone {
        id: id.as_str().to_owned(),
        soft,
        alarm,
    }
}

/// Today's tones, sample for sample (Android PcmSynth, web AlertPlayer before this change).
fn classic() -> AlarmTone {
    let soft = vec![note(TonePartial::sine(660.0, 0.35), 450, 80)];
    let alarm = vec![
        note(TonePartial::sine(880.0, 0.8), 400, 20),
        gap(200),
        note(TonePartial::sine(660.0, 0.8), 400, 20),
        gap(200),
    ];
    tone(AlarmToneId::Classic, soft, alarm)
}

fn low() -> AlarmTone {
    let soft_note = note_with_overtone(
        TonePartial::sine(440.0, 0.28),
        TonePartial::sine(880.0, 0.10),
        200,
        40,
    );
    let alarm = vec![
        note_with_overtone(
            TonePartial::sine(440.0, 0.55),
            TonePartial::sine(880.0, 0.25),
            300,
            30,
        ),
        gap(150),
        note_with_overtone(
            TonePartial::sine(523.0, 0.55),
            TonePartial::sine(1046.0, 0.25),
            300,
            30,
        ),
        gap(150),
    ];
    let soft = vec![soft_note.clone(), gap(100), soft_note];
    tone(AlarmToneId::Low, soft, alarm)
}

fn beacon() -> AlarmTone {
    let beep = note(TonePartial::sine(1000.0, 0.8), 150, 15);
    let alarm = vec![
        beep.clone(),
        gap(100),
        beep.clone(),
        gap(100),
        beep,
        gap(400),
    ];
    let soft = vec![note(TonePartial::sine(523.0, 0.35), 600, 200)];
    tone(AlarmToneId::Beacon, soft, alarm)
}

/// Steps through notes, never glides.
fn rising() -> AlarmTone {
    let soft = vec![
        note(TonePartial::sine(440.0, 0.35), 250, 40),
        note(TonePartial::sine(660.0, 0.35), 250, 40),
    ];
    let step = |freq_hz| note(TonePartial::sine(freq_hz, 0.8), 200, 20);
    let alarm = vec![
        step(523.0),
        step(659.0),
        step(784.0),
        step(1047.0),
        gap(400),
    ];
    tone(AlarmToneId::Rising, soft, alarm)
}

/// Long symmetric fades stand in for a bell's decay.
fn chime() -> AlarmTone {
    let bell = |main: f64, over: f64| {
        note_with_overtone(
            TonePartial::sine(main, 0.55),
            TonePartial::sine(over, 0.25),
            250,
            100,
        )
    };
    let soft = vec![note_with_overtone(
        TonePartial::sine(784.0, 0.28),
        TonePartial::sine(1175.0, 0.10),
        700,
        250,
    )];
    let alarm = vec![
        bell(784.0, 1175.0),
        bell(988.0, 1175.0),
        bell(1175.0, 784.0),
        gap(450),
    ];
    tone(AlarmToneId::Chime, soft, alarm)
}

/// The recipe of one tone. Limits (design §2, enforced by the tests): soft peak <= 0.40 and
/// <= 800 ms; alarm peak >= 0.70, cycle 0.8 to 1.6 s with at least 40 % sounding; every frequency
/// between 400 and 1 200 Hz.
pub(super) fn recipe(id: AlarmToneId) -> AlarmTone {
    match id {
        AlarmToneId::Classic => classic(),
        AlarmToneId::Low => low(),
        AlarmToneId::Beacon => beacon(),
        AlarmToneId::Rising => rising(),
        AlarmToneId::Chime => chime(),
    }
}

/// All tones in picker order (Classic, Low, Beacon, Rising, Chime).
pub fn alarm_tones() -> Vec<AlarmTone> {
    AlarmToneId::ALL.into_iter().map(recipe).collect()
}

/// The tone for a stored id. An unknown, empty or overlong value gives the default tone, so a
/// broken setting can never silence the connection alarm.
pub fn resolve_alarm_tone(id: &str) -> AlarmTone {
    recipe(AlarmToneId::parse(id).unwrap_or(AlarmToneId::DEFAULT))
}

/// The urgent tone of the not-connected chain at 5 minutes: fixed, never the level 3 alarm recipe
/// and independent of the tone pair, so it cannot be mistaken for the alarm or a soft reminder
/// (a quick rising triple, then a longer pause). Peak at the alarm floor, 0.70 to 1.0.
pub fn urgent_tone() -> Vec<ToneSegment> {
    let beep = |hz: f64| note(TonePartial::sine(hz, 0.85), 180, 15);
    vec![
        beep(700.0),
        gap(80),
        beep(850.0),
        gap(80),
        beep(1000.0),
        gap(500),
    ]
}

/// The positive tone on connection: 3 rising notes, under 1 s, at half the peak of the default
/// soft tone (0.35), so it is clearly gentler than any alarm.
pub fn connected_chime() -> Vec<ToneSegment> {
    let soft_peak = 0.35;
    let amp = soft_peak * 0.5;
    vec![
        note(TonePartial::sine(523.0, amp), 180, 30),
        note(TonePartial::sine(659.0, amp), 180, 30),
        note(TonePartial::sine(784.0, amp), 300, 60),
    ]
}
