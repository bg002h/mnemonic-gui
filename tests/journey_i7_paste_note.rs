//! A dropped line that may hold a secret is not repeated under the box.
use mnemonic_gui::form::card_paste;

#[test]
fn i7_the_note_does_not_repeat_a_secret_line() {
    const LINE: &str = "seed: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let ctx = egui::Context::default();
    let id = egui::Id::new("cards");
    let text = format!("{LINE}\nmk1qqqq");
    let input = egui::RawInput { events: vec![egui::Event::Paste(text)], ..Default::default() };
    let mut seen = String::new();
    let out = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.memory_mut(|m| m.request_focus(id));
            card_paste::take(ui, id, true, card_paste::INTAKE);
            card_paste::note(ui, id);
        });
    });
    for s in &out.shapes {
        if let egui::Shape::Text(t) = &s.shape {
            seen.push_str(t.galley.text());
        }
    }
    assert!(seen.contains("may hold a secret") && !seen.contains("abandon"), "{seen}");
}
