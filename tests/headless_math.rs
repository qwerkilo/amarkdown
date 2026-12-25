//! Native Rune math acceptance test through the headless app seam: inline and display LaTeX
//! render asynchronously through the bundled sandboxed typesetter while ordinary prices stay
//! text and the source buffer is never rewritten.

mod common;

use std::time::{Duration, Instant};

use rune::ElementInfo;

use common::*;

#[test]
fn native_math_renders_inline_display_and_fenced_equations_without_editing_source() {
    let root = TempRoot::new("math");
    let source = r#"# 数学公式

行内公式 $a^2 + b^2 = c^2$ 与 \(e^{i\pi}+1=0\)。

价格 $5.00 保持文本。

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$

\[
\sum_{k=1}^n k = \frac{n(n+1)}{2}
\]

```math
E = mc^2
```
"#;
    root.file("math.md", source);
    let mut rt = launch_in(root.path());
    open_card(&mut rt, "math.md");
    assert_eq!(rt.state.session.source(), source);

    // Rune math rasterizes off-thread and wakes this window; pump deterministically until all
    // three display equations have their rendered bitmap element (role=img, key=math).
    let expected_labels = [r"\int_0^1", r"\sum_{k=1}", "E = mc^2"];
    let deadline = Instant::now() + Duration::from_secs(30);
    let elements: Vec<ElementInfo> = loop {
        rt.frame(0.0);
        let elements = rt.elements();
        let ready = expected_labels.iter().all(|needle| {
            elements.iter().any(|element| {
                element.role == "img"
                    && element.key.as_deref() == Some("math")
                    && element
                        .label
                        .as_deref()
                        .is_some_and(|label| label.contains(needle))
            })
        });
        if ready {
            break elements;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for Rune math bitmaps; current tree roles: {:?}",
            elements
                .iter()
                .filter(|e| e.role == "img" || e.role == "code")
                .map(|e| (e.role, e.key.clone(), e.label.clone()))
                .collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_millis(5));
    };

    // Plain document keeps the built-in Markdown path; heading and prose stay visible.
    assert!(
        elements
            .iter()
            .any(|e| e.key.as_deref() == Some("preview-markdown"))
    );
    assert_eq!(text_exact(&elements, "数学公式").role, "heading");
    let intro = text_containing(&elements, "行内公式");
    let intro_text = intro.text.as_deref().unwrap();
    assert!(intro_text.contains("$a^2 + b^2 = c^2$"));
    assert!(intro_text.contains(r"\(e^{i\pi}+1=0\)"));
    let price = text_containing(&elements, "价格");
    assert!(price.text.as_deref().unwrap().contains("$5.00"));
    assert!(
        elements.iter().all(|element| {
            !(element.role == "img"
                && element
                    .label
                    .as_deref()
                    .is_some_and(|label| label.contains("5.00")))
        }),
        "currency stays plain text, not a math bitmap"
    );

    // Closing math fences render as rendered math rather than fallback code blocks.
    assert!(
        elements.iter().all(|element| {
            !(element.role == "code"
                && element
                    .text
                    .as_deref()
                    .is_some_and(|t| t.contains("E = mc^2")))
        }),
        "```math fence renders as math, not a code fallback"
    );
    assert_eq!(rt.state.session.source(), source);
}
