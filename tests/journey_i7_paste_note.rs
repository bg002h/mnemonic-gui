//! The note under the box counts the lines it left out and repeats none.
use mnemonic_gui::form::card_paste;

/// The note drawn after `text` is pasted into the Cards box.
fn note_after(text: String) -> String {
    let ctx = egui::Context::default();
    let id = egui::Id::new("cards");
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
    seen
}

#[test]
fn i7_the_note_does_not_repeat_a_secret_line() {
    const LINE: &str = "seed: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    assert_eq!(note_after(format!("{LINE}\nmk1qqqq")), "Pasted 1 row. Left out 1 line that is not a card.");
    assert_eq!(
        note_after("# one\n# two\n".to_string()),
        "No card in the pasted text. Left out 2 lines that are not cards."
    );
}
