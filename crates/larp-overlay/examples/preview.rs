//! Render every panel to its own PNG.
//! Run `cargo run -p larp-overlay --example preview -- ember 1 output`.

use larp_overlay::perf::{Cpu, Full, Lows, Pipelines};
use larp_overlay::settings::{Control, Setting, Status, Tag};
use larp_overlay::{Notice, PerfView, Picture, Pool, Rgb, SettingsView, Theme, Vram};
use std::io::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [theme, scale, folder] = args.as_slice() else {
        return Err("Usage: preview <theme> <scale> <output-folder>".into());
    };
    let (theme, scale) = (Theme::parse(theme), scale.parse::<f32>()?);
    std::fs::create_dir_all(folder)?;
    let save = |name: &str, p: Picture| png(&format!("{folder}/{name}.png"), &p);
    let pool = |name: &str, colour, mb: u64| Pool { name: name.into(), colour: Rgb::hex(colour), bytes: mb << 20 };
    let mut perf = PerfView {
        clock: "2026-12-19 02:53:51".into(),
        fps: Some(22.0),
        frame_ms: Some(46.5),
        frames_ms: (0..400).map(|i| 40.0 + (i * 7 % 11) as f32 + if i % 60 == 0 { 60.0 } else { 0.0 }).collect(),
        render: Some(([1280, 720], [1920, 1080])),
        lows: Some(Lows { one_percent_ms: 111.0, tenth_percent_ms: 150.0, longest_ms: 160.3 }),
        ..PerfView::default()
    };
    save("f9-compact", perf.draw(&theme, 0.75 * scale, 100))?;
    perf.full = Some(Box::new(Full {
        gpu_percent: Some(98.0),
        copied_mb: Some(3.0),
        cpu: Some(Cpu { own: 41.0, pc: 92.0, busiest_thread: Some(77.0) }),
        ram: 6 << 30,
        vram: Some(Vram {
            used: 4800 << 20, target: Some(4900 << 20), budget: 5200 << 20,
            pools: vec![
                pool("streamed textures", 0xf97316, 1640), pool("texture objects", 0xfbbf24, 1200),
                pool("title memory copies", 0x4ade80, 700), pool("geometry pieces", 0xc084fc, 560),
                pool("fed graphics heap", 0x38bdf8, 210), pool("the smaller ones", 0x64748b, 90),
            ],
        }),
        pipelines: Pipelines { ready: 101_679, making: 8, queued: 412 },
        ..Full::default()
    }));
    save("f9", perf.draw(&theme, 0.75 * scale, 100))?;
    let row = |label: &str, value: &str, when: &str| Setting {
        label: label.into(), value: value.into(), control: Control::Step, when: Tag::new(when, when == "next start"),
    };
    let settings = SettingsView {
        tabs: ["Picture", "Untested", "Controls"].map(String::from).into(),
        note: "Read in the title's code.".into(),
        rows: [
            ("Resolution", "1920x1080", "next start"), ("Frame rate", "default (60)", "now"), ("Upscaler", "fsr", "now, resets"),
            ("Upscaler mode", "balanced", "now, resets"), ("Motion blur", "off", "now"), ("Texture detail", "1 level down", "now"),
            ("Draw distance", "default (title)", "now"), ("Frame generation", "2x", "now"), ("Frame generator", "mvfg", "now"),
        ].iter().cycle().take(38).map(|&(a, b, c)| row(a, b, c)).collect(),
        selected: 8,
        about: "The generator of the extra frames. DLSS needs an RTX card; FSR and MVFG run on any card.".into(),
        effect: Tag::new("Takes effect at once.", false),
        status: Status { text: "MVFG: ready, 2x".into(), problem: false },
        hints: "Up/Down move  Left/Right page  Enter change  Del default  Esc close".into(),
        ..SettingsView::default()
    };
    save("f10", settings.draw(&theme, scale, 100))?;
    let progress = Notice::Progress {
        headline: "Loading shaders from the cache".into(),
        detail: Some("The game's menu opens when this is done.".into()),
        done: Some((51_204, 101_679)),
        warning: None,
    };
    save("loading", progress.draw(&theme, 0.75 * scale, 1280.0, 100))
}

fn png(path: &str, p: &Picture) -> Result<(), Box<dyn std::error::Error>> {
    let mut raw = Vec::new();
    for (row, alpha) in p.pixels.chunks(p.width as usize).zip(p.alpha.chunks(p.width as usize)) {
        raw.push(0);
        row.iter().zip(alpha).for_each(|(c, &a)| raw.extend([c[0], c[1], c[2], a]));
    }
    // Stored deflate blocks: no compression library for an example.
    let mut data = vec![0x78, 1];
    let blocks = raw.chunks(65535).count();
    for (i, b) in raw.chunks(65535).enumerate() {
        data.push(u8::from(i + 1 == blocks));
        data.extend((b.len() as u16).to_le_bytes());
        data.extend((!(b.len() as u16)).to_le_bytes());
        data.extend(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + u32::from(v)) % 65521;
        b = (b + a) % 65521;
    }
    data.extend((b << 16 | a).to_be_bytes());
    let mut out = std::fs::File::create(path)?;
    out.write_all(b"\x89PNG\r\n\x1a\n")?;
    let mut head = Vec::from(p.width.to_be_bytes());
    head.extend(p.height.to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    for (kind, body) in [(b"IHDR", &head), (b"IDAT", &data), (b"IEND", &Vec::new())] {
        let chunk: Vec<u8> = kind.iter().chain(body).copied().collect();
        let mut crc = !0u32;
        for &v in &chunk {
            crc ^= u32::from(v);
            for _ in 0..8 {
                crc = crc >> 1 ^ if crc & 1 != 0 { 0xEDB8_8320 } else { 0 };
            }
        }
        out.write_all(&(body.len() as u32).to_be_bytes())?;
        out.write_all(&chunk)?;
        out.write_all(&(!crc).to_be_bytes())?;
    }
    Ok(())
}
