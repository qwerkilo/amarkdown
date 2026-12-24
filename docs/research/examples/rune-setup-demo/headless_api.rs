//! Programmatic headless test (cargo test). Verified against rune dev fe9b5cf on aarch64 Linux.
//! Copy to <app>/tests/headless_api.rs.
use rune::{App, AppSpec, Cx, El, Env, Key, KeyEvent, Mods, col, el, text};

#[derive(Default)]
struct State {
    count: u32,
    keys: Vec<String>,
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    col()
        .size(320.0, 200.0)
        .gap(8.0)
        .child(text(format!("Count: {}", s.count)).key("label"))
        .child(
            el().key("inc")
                .role("button")
                .label("Increment")
                .size(80.0, 32.0)
                .on_press(|s: &mut State| s.count += 1),
        )
        .child(el().key("tail").size(80.0, 20.0))
}

#[test]
fn headless_runtime_drives_clicks_keys_and_reads_tree() {
    let spec = AppSpec {
        on_key: Some(|s: &mut State, ev: &KeyEvent, _tx: &mut rune::Tx| {
            if let Key::Text(t) = &ev.key {
                s.keys.push(t.clone());
                true
            } else {
                false
            }
        }),
        ..AppSpec::new("Counter", (320.0, 200.0), State::default, view)
    };
    let app = App::new(spec);
    let mut rt = app.headless_runtime((320.0, 200.0), Env::new(true, 2.0));
    rt.frame(0.0);

    // Find by key / click by key / click by role+accessible name.
    let (x, y) = rt.find("inc").expect("inc element exists");
    assert!(x > 0.0 && y > 0.0);
    rt.click("inc"); // settle + frame + pointer move/down/up + frame
    assert_eq!(rt.state.count, 1);

    // Typed text reaches AppSpec::on_key when nothing focused.
    rt.key(KeyEvent { key: Key::Text("a".into()), mods: Mods::default() });
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.keys, ["a"]);

    // Layout/drawn rect readback: ElementInfo { key, rect, role, focused, ... }.
    let els = rt.elements();
    let inc = els.iter().find(|e| e.key.as_deref() == Some("inc")).expect("inc in elements()");
    assert_eq!(inc.role, "button");
    assert!(inc.rect[2] > 0.0 && inc.rect[3] > 0.0);

    // Present values + accessibility tree JSON.
    assert!(rt.presented("inc").is_some());
    let a11y = rt.accessibility_json();
    assert!(a11y.to_string().contains("Increment"));

    // Resize viewport, then click through role + accessible name.
    rt.set_viewport((480.0, 240.0), 2.0);
    rt.frame(1.0 / 60.0);
    rt.click_by_role("button", "Increment");
    assert_eq!(rt.state.count, 2);
    assert!(rt.find_by_role("button", "Increment").is_ok());
}
