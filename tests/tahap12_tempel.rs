//! Tombol Tempel di layar sentuh: papan klip hanya dibaca saat tombolnya diketuk.
#![cfg(windows)]
use cancut::ui::tempel::Tempel;
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};
use std::cell::Cell;

struct Layar {
    ctx: egui::Context,
    tempel: Tempel,
    /// API key dan kolom teks biasa.
    isi: [String; 2],
    dibaca: Cell<u32>,
    klip: Option<&'static str>,
    kolom: [Rect; 2],
    waktu: f64,
}
impl Layar {
    fn baru(klip: Option<&'static str>) -> Layar {
        let ctx = egui::Context::default();
        cancut::ui::theme::setup(&ctx);
        let mut l = Layar { ctx, tempel: Default::default(), isi: Default::default(), dibaca: Cell::new(0), klip, kolom: [Rect::NOTHING; 2], waktu: 0.0 };
        l.gambar(vec![]);
        l.gambar(vec![]);
        l
    }
    fn gambar(&mut self, events: Vec<Event>) {
        self.waktu += 0.1;
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 500.0))), time: Some(self.waktu), events, ..Default::default() };
        let (n, klip) = (&self.dibaca, self.klip);
        self.tempel.saring(&mut raw, || {
            n.set(n.get() + 1);
            klip.map(String::from)
        });
        let ctx = self.ctx.clone();
        let mut o = ctx.run_ui(raw, |ui| {
            self.kolom[0] = ui.add(egui::TextEdit::singleline(&mut self.isi[0]).password(true)).rect;
            ui.add_space(380.0);
            self.kolom[1] = ui.add_sized([380.0, 50.0], egui::TextEdit::multiline(&mut self.isi[1])).rect;
            self.tempel.tampil(ui.ctx());
        });
        // Tidak ada GPU di tes ini.
        o.textures_delta.clear();
    }
    fn ketuk(&mut self, p: Pos2) {
        for pressed in [true, false] {
            self.gambar(vec![Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
        }
        self.gambar(vec![]);
    }
}

#[test]
fn api_key_ditempel_hanya_saat_diketuk() {
    let mut l = Layar::baru(Some("sk-uji-123\n"));
    assert!(l.tempel.letak.is_none(), "tombol hanya muncul saat mengetik");
    l.ketuk(l.kolom[0].center());
    let r = l.tempel.letak.expect("tombol harus muncul");
    l.gambar(vec![Event::Text("a".into())]);
    l.ketuk(pos2(20.0, 200.0));
    l.ketuk(l.kolom[0].center());
    assert_eq!((l.dibaca.get(), l.isi[0].as_str()), (0, "a"), "papan klip tidak boleh dibaca sebelum tombol diketuk");
    l.ketuk(r.center());
    assert_eq!((l.dibaca.get(), l.isi[0].trim()), (1, "ask-uji-123"));
    // Kolomnya tetap aktif, dan tidak dibaca lagi dengan sendirinya.
    l.gambar(vec![Event::Text("b".into())]);
    assert!(l.dibaca.get() == 1 && l.isi[0].ends_with('b') && l.tempel.letak.is_some(), "{}", l.isi[0]);
}

#[test]
fn batal_dan_papan_klip_kosong() {
    let mut l = Layar::baru(None);
    l.ketuk(l.kolom[0].center());
    let r = l.tempel.letak.unwrap();
    // Jari digeser keluar tombol sebelum diangkat.
    let tekan = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    l.gambar(vec![tekan(r.center(), true)]);
    l.gambar(vec![tekan(pos2(20.0, 200.0), false)]);
    assert_eq!(l.dibaca.get(), 0);
    l.ketuk(r.center());
    assert_eq!((l.dibaca.get(), l.isi[0].as_str()), (1, ""));
}

#[test]
fn tombol_tidak_menutupi_kolom_yang_diisi() {
    let mut l = Layar::baru(Some("baris satu\nbaris dua"));
    l.ketuk(l.kolom[1].center());
    let r = l.tempel.letak.unwrap();
    assert!(!r.intersects(l.kolom[1]), "{r:?} menutupi {:?}", l.kolom[1]);
    l.ketuk(r.center());
    assert_eq!(l.isi[1], "baris satu\nbaris dua");
}
