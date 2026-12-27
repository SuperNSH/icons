use gallery_export::{ExportJob, save};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

#[component]
fn Saving() -> impl IntoElement {
    let state = signal(String::from("waiting"));
    view()
        .child(text(move || state.get()))
        .child(text("Export").on_press(move |_: &()| {
            spawn(async move {
                let job = ExportJob {
                    name: "dot.svg".into(),
                    svg: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2"/>"#.into(),
                    ..ExportJob::default()
                };
                state.set(match save(job).await {
                    Ok(true) => "saved".into(),
                    Ok(false) => "cancelled".into(),
                    Err(_) => "failed".into(),
                });
            });
        }))
}

fn start() -> Headless {
    let config = EngineConfig::new(Root::of::<Saving>());
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("text:waiting").expect("the screen");
    app
}

fn export(app: &mut Headless, outcome: &str) {
    app.press("text:Export").expect("the export button");
    app.wait_for(&format!("text:{outcome}")).expect(outcome);
}

#[test]
fn the_chosen_file_gets_the_export() {
    let path = std::env::temp_dir().join(format!("gallery-export-{}.svg", std::process::id()));
    let mut app = start();
    app.on_save_dialog(Some(path.clone()))
        .expect("a save dialog");
    export(&mut app, "saved");
    let written = std::fs::read_to_string(&path).expect("the file");
    std::fs::remove_file(&path).ok();
    assert!(written.starts_with("<svg"), "{written}");
}

#[test]
fn a_cancelled_dialog_saves_nothing() {
    let mut app = start();
    app.on_save_dialog(None).expect("a save dialog");
    export(&mut app, "cancelled");
}

#[test]
fn a_platform_without_a_dialog_reports_the_failure() {
    let mut app = start();
    export(&mut app, "failed");
}
