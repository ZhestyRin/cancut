//! Pengujian empiris impor subtitle `.ass` dan `.ssa` (issue #41):
//! parsing waktu/teks, gaya ASS/SSA, skala PlayResX/Y, tag inline & pemberitahuan,
//! serta integrasi ke Editor/Project, evaluasi scene (pratinjau & ekspor), dan TextRenderer.
use cancut::commands::{Command, Editor, NoServices};
use cancut::model::{Content, Project, TPS, ticks};
use cancut::scene::evaluate;
use cancut::takarir::{self, is_ass, read, read_ass};
use cancut::text::TextRenderer;

const SAMPLE_ASS: &str = "\
[Script Info]
; Contoh file ASS bergaya fansub
Title: Contoh Anime
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 720

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Noto Sans,36,&H00FFFFFF,&H000000FF,&H00102030,&H80000000,-1,0,0,0,100,100,1.8,0,1,3.6,2,2,20,20,36,1
Style: Sign,MissingCustomFont,48,&H0000FFFF,&H000000FF,&H00000000,&H40112233,0,-1,0,0,100,100,0,0,3,0,0,8,10,10,24,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
Comment: 0,0:00:00.00,0:00:05.00,Default,,0,0,0,,Ini komentar dan tidak boleh masuk
Dialogue: 0,0:00:05.50,0:00:08.00,Default,MC,0,0,0,,Baris kedua, tetap utuh meski ada koma!\\NBaris bawah\\hspasi
Dialogue: 1,0:00:01.25,0:00:04.00,Sign,Tanda,0,0,0,,{\\pos(640,180)\\fad(250,400)\\c&H0000FF&}Papan Nama
Dialogue: 0,0:00:01.25,0:00:03.50,Default,MC,0,0,0,,{\\i1\\fs72\\alpha&H80&}Halo dunia!
Dialogue: 0,0:00:09.00,0:00:11.00,Default,,0,0,0,,{\\p1}m 0 0 l 100 0 100 100 0 100{\\p0}
Dialogue: 0,0:00:10.00,0:00:12.00,Default,,0,0,0,,{\\k50}Ka{\\kf60}ra{\\frz30\\t(0,500,\\fs60)\\clip(0,0,100,100)\\move(10,10,20,20)}oke
";

#[test]
fn ass_teks_waktu_urutan_dan_komentar() {
    assert!(is_ass(SAMPLE_ASS));
    let plain = read(SAMPLE_ASS).expect("read() harus menerima format ASS");
    // Baris Comment dan baris vektor murni ({\p1}...{\p0}) tidak ikut masuk.
    assert_eq!(plain.len(), 4);
    // Urutan terurut menurut (start, layer):
    // 1. 1.25s layer 0 -> "Halo dunia!"
    // 2. 1.25s layer 1 -> "Papan Nama"
    // 3. 5.50s -> koma & \N & \h utuh
    // 4. 10.00s -> "Karaoke" tanpa tag
    assert_eq!(plain[0], (ticks(1.25), ticks(3.50), "Halo dunia!".into()));
    assert_eq!(plain[1], (ticks(1.25), ticks(4.00), "Papan Nama".into()));
    assert_eq!(
        plain[2],
        (ticks(5.50), ticks(8.00), "Baris kedua, tetap utuh meski ada koma!\nBaris bawah\u{00A0}spasi".into())
    );
    assert_eq!(plain[3], (ticks(10.00), ticks(12.00), "Karaoke".into()));
}

#[test]
fn ass_gaya_warna_posisi_dan_skala_playres() {
    // Proyek 1920x1080 (berbeda dari PlayRes 1280x720).
    let imp = read_ass(SAMPLE_ASS, (1920, 1080)).expect("read_ass gagal");
    assert_eq!(imp.cues.len(), 4);

    // Cue 0: Default + inline {\i1\fs72\alpha&H80&}
    let c0 = &imp.cues[0];
    assert_eq!(c0.style.font, "Noto Sans");
    assert!(c0.style.bold);
    assert!(c0.style.italic);
    // fs=72 di PlayResY=720 -> 0.10 dari tinggi kanvas (108px di 1080p)
    assert!((c0.style.size - 0.10).abs() < 1e-4, "size={}", c0.style.size);
    // OutlineColour &H00102030 -> BGR (0x10, 0x20, 0x30) -> RGB [0x30, 0x20, 0x10] = [48, 32, 16]
    assert_eq!(c0.style.outline_color, [0x30, 0x20, 0x10]);
    assert_eq!(c0.style.color, [255, 255, 255]);
    // \alpha&H80& -> opacity ~ 1.0 - 128/255 = 0.498
    assert!((c0.opacity - (1.0 - 128.0 / 255.0)).abs() < 1e-3);
    assert!(c0.style.shadow);
    assert!(!c0.style.background);

    // Cue 1: Sign (BorderStyle=3 opaque box) + \pos(640,180) + \fad(250,400) + \c&H0000FF& (merah)
    let c1 = &imp.cues[1];
    assert_eq!(c1.style.font, "MissingCustomFont");
    assert_eq!(c1.style.color, [255, 0, 0]);
    assert!(c1.style.background);
    assert!(!c1.style.shadow);
    assert_eq!(c1.style.background_color, [0x33, 0x22, 0x11]);
    // \pos(640, 180) di 1280x720 -> x = 0.0, y = 180/720 - 0.5 = -0.25
    assert!((c1.x - 0.0).abs() < 1e-4, "x={}", c1.x);
    assert!((c1.y - (-0.25)).abs() < 1e-4, "y={}", c1.y);
    assert_eq!(c1.fade_in, ticks(0.25));
    assert_eq!(c1.fade_out, ticks(0.40));

    // Cue 2: Default style tanpa inline override: fs=36/720 = 0.05, outline=3.6/36 = 0.10
    let c2 = &imp.cues[2];
    assert!((c2.style.size - 0.05).abs() < 1e-4);
    assert!((c2.style.outline - 0.10).abs() < 1e-4);
    assert!((c2.style.spacing - 0.05).abs() < 1e-4);
    assert!(c2.y > 0.30, "alignment 2 harus di bawah, y={}", c2.y);

    // Proyek vertikal 1080x1920: em = size * min(1080, 1920) = size * 1080 harus tetap 36 * (1920/720) = 96px.
    let imp_vert = read_ass(SAMPLE_ASS, (1080, 1920)).expect("read_ass vertikal gagal");
    let em_vert = imp_vert.cues[2].style.size * 1080.0;
    assert!((em_vert - 96.0).abs() < 0.1, "em_vert={em_vert}");

    // Daftar huruf dan tag belum didukung tercatat untuk pemberitahuan pengguna.
    assert!(imp.fonts.contains(&"Noto Sans".to_string()));
    assert!(imp.fonts.contains(&"MissingCustomFont".to_string()));
    for expected in ["\\clip", "\\fr", "\\k (karaoke)", "\\move", "\\p (vektor)", "\\t"] {
        assert!(
            imp.unsupported.iter().any(|u| u == expected),
            "tag {expected} harus dilaporkan, dapat: {:?}",
            imp.unsupported
        );
    }
}

#[test]
fn ssa_v4_format_lama_warna_desimal_dan_perataan() {
    let ssa = "\
[Script Info]
ScriptType: v4.00
PlayResX: 640
PlayResY: 480

[V4 Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, TertiaryColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, AlphaLevel, Encoding
Style: Default,Arial,24,65535,16777215,0,0,0,0,1,2,1,6,10,10,20,0,1

[Events]
Format: Marked, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
Dialogue: Marked=0,0:00:01.00,0:00:03.00,Default,,0,0,0,,Teks atas SSA
Dialogue: Marked=0,0:00:03.50,0:00:05.00,Default,,0,0,0,,{\\a10}Teks tengah SSA
";
    assert!(is_ass(ssa));
    let imp = read_ass(ssa, (1920, 1080)).expect("SSA v4 harus bisa dibaca");
    assert_eq!(imp.cues.len(), 2);
    // 65535 = 0x0000FFFF -> BGR (0, 255, 255) -> RGB kuning [255, 255, 0]
    assert_eq!(imp.cues[0].style.color, [255, 255, 0]);
    // SSA alignment 6 -> ASS 8 (atas tengah) -> y negatif
    assert!(imp.cues[0].y < -0.3, "SSA alignment 6 harus di atas, y={}", imp.cues[0].y);
    // Inline \a10 -> ASS 5 (tengah) -> y == 0.0
    assert!((imp.cues[1].y - 0.0).abs() < 1e-4, "SSA \\a10 harus di tengah, y={}", imp.cues[1].y);
    assert_eq!(imp.cues[1].style.text, "Teks tengah SSA");
}

#[test]
fn integrasi_editor_tumpang_tindih_scene_render_dan_undo() {
    let mut ed = Editor::new(Project::new("uji-ass", "Uji ASS"));
    let p0 = ed.snapshot();
    let imp = read_ass(SAMPLE_ASS, p0.ratio.size(1080)).unwrap();
    let items = imp.to_styled_subtitles();

    ed.apply(&Command::AddStyledSubtitles { items }, &NoServices).expect("AddStyledSubtitles gagal");
    let p1 = ed.snapshot();

    // Semua 4 cue tersimpan sebagai subtitle, dan 2 cue yang bersamaan di t=2.0s tampil sekaligus (tidak saling menimpa).
    assert_eq!(takarir::count(&p1), 4);
    let layers_at_2s = evaluate(&p1, 2 * TPS, None);
    assert_eq!(layers_at_2s.len(), 2, "Dua baris ASS bersamaan di t=2s harus sama-sama dievaluasi untuk pratinjau & ekspor");

    // Pastikan TextRenderer benar-benar bisa menggambar gaya hasil impor ASS ke RGBA frame non-kosong.
    let mut tr = TextRenderer::new();
    for clip in p1.clips() {
        if let Content::Text(st) = &clip.content {
            let frame = tr.render(st, 640, 360, 1.0, 1.0, 0.5);
            assert!(frame.w > 0 && frame.h > 0 && frame.data.iter().any(|&b| b > 0));
        }
    }

    // Undo sekali harus menghapus seluruh impor ASS sekaligus.
    assert!(ed.undo().is_some());
    assert_eq!(takarir::count(&ed.snapshot()), 0);
}
