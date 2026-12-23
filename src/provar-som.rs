//! Valida e compara arquivos PCM estéreo produzidos pelo comando wav da CLI.
#[path = "../local/engine/apps/dwrc/src/som.rs"]
mod som;
use som::Mix;
use std::fs;
fn main() {
    let mut troca = Mix::new(true);
    for i in 0..88_200 {
        let x = if i % 2 == 0 { 0.99997 } else { -1. };
        if i == 40000 {
            troca.enable(false);
        }
        let (l, r) = troca.frame(x, x);
        assert!(l.is_finite() && l == r);
        if i < 40000 {
            assert!(l.abs() <= 0.89001);
        }
        if i > 41200 {
            assert_eq!(l, x);
        }
    }
    troca.reset();
    assert_eq!(troca.frame(0., 0.), (0., 0.));
    for name in std::env::args().skip(1) {
        let mut buf = fs::read(format!("local/cel4/audio/{name}.wav")).unwrap();
        assert_eq!(&buf[0..4], b"RIFF");
        assert_eq!(&buf[8..16], b"WAVEfmt ");
        assert_eq!(&buf[20..24], &[1, 0, 2, 0]);
        assert_eq!(&buf[24..28], &44100u32.to_le_bytes());
        assert_eq!(&buf[34..40], b"\x10\x00data");
        let mut wet = Mix::new(true);
        let mut dry = Mix::new(false);
        let mut peak = 0f32;
        for c in buf[44..].chunks_exact_mut(4) {
            let f = |i| i16::from_le_bytes([c[i], c[i + 1]]) as f32 / 32768.;
            let (l, r) = (f(0), f(2));
            assert_eq!(dry.frame(l, r), (l, r));
            let (a, b) = wet.frame(l, r);
            for (j, v) in [a, b].into_iter().enumerate() {
                assert!(v.is_finite() && v.abs() < 0.89001);
                peak = peak.max(v.abs());
                c[2 * j..2 * j + 2].copy_from_slice(&((v * 32768.).round() as i16).to_le_bytes());
            }
        }
        println!(
            "{name}   {} frames   pico {:.2} dBFS",
            (buf.len() - 44) / 4,
            peak.log10() * 20.
        );
        fs::write(format!("local/cel4/audio/{name}-cel.wav"), buf).unwrap();
    }
}
