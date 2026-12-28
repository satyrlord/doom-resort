//! Arrangement data for the fallback band.

// MIDI notes used by the backing band.
const D3: u8 = 50;
const EB3: u8 = 51;
const FS3: u8 = 54;
const G3: u8 = 55;
const A3: u8 = 57;
const BB3: u8 = 58;
const C4: u8 = 60;
const D4: u8 = 62;
const EB4: u8 = 63;
const F4: u8 = 65;
const FS4: u8 = 66;
const G4: u8 = 67;
const A4: u8 = 69;
const BB4: u8 = 70;
const C5: u8 = 72;
const D5: u8 = 74;
const EB5: u8 = 75;
const FS5: u8 = 78;
const G5: u8 = 79;
const A5: u8 = 81;

// Tuba bass roots (16 bars per section, 2 steps per bar = 32 steps).
// D Hijaz (D, Eb, F#, G, A, Bb, C) & G Harmonic Minor cadence.
const BASS_A: [u8; 32] = [
    D3, A3, D3, A3, D3, EB3, D3, A3, // 1-4: D Hijaz stomp
    EB3, BB3, EB3, G3, D3, A3, D3, A3, // 5-8: Eb tension -> D home
    G3, D3, G3, D3, C4, G3, C4, G3, // 9-12: Gm -> Cm push
    EB3, BB3, D3, A3, A3, G3, FS3, A3, // 13-16: Balkan turnaround
];
const BASS_B: [u8; 32] = [
    G3, D3, G3, D3, G3, FS3, G3, D3, // 1-4: G minor cocek bounce
    EB3, BB3, EB3, BB3, D3, A3, D3, A3, // 5-8: Eb -> D7
    C4, G3, C4, G3, G3, D3, G3, D3, // 9-12: Cm -> Gm
    EB3, D3, A3, E_LOW, D3, EB3, FS3, A3, // 13-16: spicy cadence
];
const E_LOW: u8 = 52; // E3 passing tone in A7 turnaround

const BASS_C: [u8; 32] = [
    D3, A3, FS3, A3, G3, D3, G3, D3, // 1-4: triumphant brass climb
    EB3, BB3, EB3, BB3, D3, A3, D3, A3, // 5-8
    D3, FS3, A3, D3, G3, BB3, D3, G3, // 9-12
    C4, G3, EB3, BB3, A3, A3, D3, A3, // 13-16
];

// Each bar supplies three MIDI notes for the offbeat horns.
const D_MAJOR: [u8; 3] = [D4, FS4, A4];
const G_MINOR: [u8; 3] = [G4, BB4, D5];
const EB_MAJOR: [u8; 3] = [EB4, G4, BB4];
const C_MINOR: [u8; 3] = [C4, EB4, G4];
const A_SEVENTH: [u8; 3] = [A3, CS4, G4];

const CHORDS_A: [[u8; 3]; 16] = [
    D_MAJOR, D_MAJOR, D_MAJOR, EB_MAJOR, EB_MAJOR, EB_MAJOR, D_MAJOR, D_MAJOR, G_MINOR, G_MINOR,
    C_MINOR, C_MINOR, EB_MAJOR, D_MAJOR, A_SEVENTH, D_MAJOR,
];
const CS4: u8 = 61;

const CHORDS_B: [[u8; 3]; 16] = [
    G_MINOR, G_MINOR, G_MINOR, G_MINOR, EB_MAJOR, EB_MAJOR, D_MAJOR, D_MAJOR, C_MINOR, C_MINOR,
    G_MINOR, G_MINOR, EB_MAJOR, A_SEVENTH, D_MAJOR, A_SEVENTH,
];

const CHORDS_C: [[u8; 3]; 16] = [
    D_MAJOR, D_MAJOR, G_MINOR, G_MINOR, EB_MAJOR, EB_MAJOR, D_MAJOR, D_MAJOR, D_MAJOR, D_MAJOR,
    G_MINOR, G_MINOR, C_MINOR, EB_MAJOR, A_SEVENTH, D_MAJOR,
];

// A trumpet entry gives the pitch, harmony interval in semitones and trill flag.
type Trumpet = (u8, i8, bool);
const REST: Trumpet = (0, 0, false);

const fn major(pitch: u8) -> Trumpet {
    (pitch, -4, false)
}

const fn minor(pitch: u8) -> Trumpet {
    (pitch, -3, false)
}

const fn trill(note: Trumpet) -> Trumpet {
    (note.0, note.1, true)
}

// Each pair of 32-entry tables plays twice per 16-bar section.
const MELODY_A1: [Trumpet; 32] = [
    // Festive Romanian fanfara resort promenade in D Hijaz
    major(A4),
    minor(BB4),
    trill(major(A4)),
    major(G4),
    major(FS4),
    major(G4),
    major(A4),
    REST,
    major(A4),
    trill(major(D5)),
    major(C5),
    minor(BB4),
    major(A4),
    major(G4),
    major(FS4),
    REST,
    minor(EB4),
    major(G4),
    trill(minor(BB4)),
    major(A4),
    major(G4),
    major(FS4),
    minor(EB4),
    major(D4),
    major(FS4),
    major(A4),
    trill(major(G4)),
    major(FS4),
    major(D4),
    REST,
    major(FS4),
    major(G4),
];
const MELODY_A2: [Trumpet; 32] = [
    major(G4),
    minor(BB4),
    trill(minor(D5)),
    major(C5),
    minor(BB4),
    major(A4),
    major(G4),
    REST,
    minor(C5),
    trill(minor(EB5)),
    minor(D5),
    major(C5),
    minor(BB4),
    major(A4),
    major(G4),
    REST,
    minor(BB4),
    major(G4),
    minor(EB4),
    major(G4),
    trill(major(FS4)),
    major(A4),
    major(D5),
    REST,
    major(C5),
    minor(BB4),
    trill(major(A4)),
    major(G4),
    major(FS4),
    minor(EB4),
    major(D4),
    REST,
];

const MELODY_B1: [Trumpet; 32] = [
    // Bouncy syncopated cocek romp
    trill(minor(D5)),
    REST,
    minor(BB4),
    minor(D5),
    major(C5),
    minor(BB4),
    major(A4),
    major(G4),
    major(G4),
    trill(minor(BB4)),
    major(A4),
    major(G4),
    major(FS4),
    major(G4),
    major(A4),
    REST,
    trill(minor(EB5)),
    minor(D5),
    major(C5),
    minor(BB4),
    major(G4),
    minor(BB4),
    minor(EB5),
    REST,
    trill(major(D5)),
    major(C5),
    minor(BB4),
    major(A4),
    major(FS4),
    major(A4),
    major(D5),
    REST,
];
const MELODY_B2: [Trumpet; 32] = [
    minor(C5),
    trill(minor(EB5)),
    minor(D5),
    major(C5),
    major(G4),
    minor(C5),
    minor(EB5),
    REST,
    trill(minor(D5)),
    minor(BB4),
    major(G4),
    minor(BB4),
    minor(D5),
    REST,
    minor(BB4),
    major(A4),
    major(G4),
    minor(EB4),
    minor(F4),
    major(G4),
    trill(major(A4)),
    major(G4),
    major(FS4),
    minor(EB4),
    major(D4),
    major(FS4),
    trill(major(A4)),
    major(CS4 + 12),
    major(D5),
    REST,
    major(A4),
    REST,
];

const MELODY_C1: [Trumpet; 32] = [
    // Soaring high-register fanfare climax!
    trill(major(D5)),
    major(FS5),
    trill(major(A5)),
    major(G5),
    major(FS5),
    major(D5),
    major(A4),
    REST,
    trill(minor(G5)),
    minor(D5),
    minor(BB4),
    minor(D5),
    minor(G5),
    REST,
    major(FS5),
    major(D5),
    trill(minor(EB5)),
    minor(G5),
    minor(EB5),
    minor(BB4),
    trill(major(D5)),
    major(FS5),
    major(D5),
    major(A4),
    major(FS4),
    major(A4),
    major(D5),
    trill(major(FS5)),
    major(G5),
    major(FS5),
    major(D5),
    REST,
];
const MELODY_C2: [Trumpet; 32] = [
    trill(major(A5)),
    major(G5),
    major(FS5),
    minor(EB5),
    major(D5),
    major(FS5),
    major(A5),
    REST,
    minor(G5),
    major(FS5),
    minor(EB5),
    major(D5),
    trill(minor(BB4)),
    minor(D5),
    minor(G5),
    REST,
    trill(minor(EB5)),
    minor(D5),
    major(C5),
    minor(BB4),
    major(A4),
    minor(BB4),
    major(C5),
    minor(EB5),
    trill(major(D5)),
    major(A4),
    major(FS4),
    major(A4),
    trill(major(D5)),
    REST,
    major(A5),
    REST,
];

pub(super) struct Section {
    pub bass: [u8; 32],
    pub chords: [[u8; 3]; 16],
    melody: [[Trumpet; 32]; 2],
}

impl Section {
    pub fn trumpet(&self, bar: usize, pos: usize) -> Trumpet {
        let eighth = (bar * 8 + pos / 2) % 64;
        self.melody[eighth / 32][eighth % 32]
    }
}

pub(super) const SECTIONS: [Section; 3] = [
    Section {
        bass: BASS_A,
        chords: CHORDS_A,
        melody: [MELODY_A1, MELODY_A2],
    },
    Section {
        bass: BASS_B,
        chords: CHORDS_B,
        melody: [MELODY_B1, MELODY_B2],
    },
    Section {
        bass: BASS_C,
        chords: CHORDS_C,
        melody: [MELODY_C1, MELODY_C2],
    },
];
