//! Native Rune math acceptance test through the headless app seam: inline and display LaTeX
//! render asynchronously through the bundled sandboxed typesetter while ordinary prices stay
//! text and the source buffer is never rewritten.

mod common;

use rune::ElementInfo;

use common::*;

use amarkdown::strings;

fn math_image(elements: &[ElementInfo], needle: &str) -> bool {
    elements.iter().any(|element| {
        !element.exiting
            && element.role == "img"
            && element
                .accessible_name
                .as_deref()
                .or(element.label.as_deref())
                .is_some_and(|name| name.contains(needle))
    })
}

fn text_with(elements: &[ElementInfo], needle: &str) -> ElementInfo {
    elements
        .iter()
        .find(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains(needle))
        })
        .unwrap_or_else(|| panic!("no live text element containing {needle:?}"))
        .clone()
}

#[test]
fn native_math_renders_inline_display_and_fenced_equations_without_editing_source() {
    let root = TempRoot::new("math");
    // The first math renderer job can spend its 250 ms wall-clock budget warming the worker and
    // fail on a busy host. Keep an unasserted warm-up formula first so the formulas this test
    // checks run after the worker/fonts are warm while still exercising real async rendering.
    let source = r#"$$q$$

# 数学公式

行内公式 $a^2 + b^2 = c^2$。

括号公式 \(e^{i\pi}+1=0\)。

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

```latex
F = ma
```
"#;
    let control = r#"# 数学公式

行内公式 \$a^2 + b^2 = c^2\$。

括号公式 \\(e^{i\pi}+1=0\\)。

价格 \$5.00 保持文本。
"#;
    root.file("math.md", source);
    root.file("control.md", control);

    // Render an escaped-delimiter control with identical visible text but no math syntax; if
    // inline math did not render as an overlay, the paragraph geometry would match this control.
    let mut control_rt = launch_in(root.path());
    open_card(&mut control_rt, "control.md");
    let control_elements = control_rt.elements();
    let control_dollar = text_with(&control_elements, "行内公式");
    let control_paren = text_with(&control_elements, "括号公式");
    let control_price = text_with(&control_elements, "价格");
    assert_eq!(
        control_dollar.text.as_deref(),
        Some("行内公式 $a^2 + b^2 = c^2$。")
    );
    assert_eq!(
        control_paren.text.as_deref(),
        Some(r"括号公式 \(e^{i\pi}+1=0\)。")
    );
    assert_eq!(control_price.text.as_deref(), Some("价格 $5.00 保持文本。"));

    let mut rt = launch_in(root.path());
    open_card(&mut rt, "math.md");
    assert_eq!(rt.state.session.source(), source);

    // Display equations ($$…$$, \[…\], ```math and ```latex) render as math images with their
    // TeX source exposed as the accessible name.
    let expected_display = [r"\int_0^1", r"\sum_{k=1}", "E = mc^2", "F = ma"];
    let elements = pump_until_elements(&mut rt, "display math bitmaps", |elements| {
        expected_display
            .iter()
            .all(|needle| math_image(elements, needle))
    });
    for needle in expected_display {
        assert!(
            math_image(&elements, needle),
            "display math image missing accessible TeX label containing {needle:?}"
        );
    }

    // Inline $…$ and \(...\) math render as inline image overlays: each paragraph's laid-out
    // text size differs from its no-math control, while the price line matches the control
    // exactly.
    let changed = |math: &ElementInfo, plain: &ElementInfo| match (math.text_size, plain.text_size)
    {
        (Some(math), Some(plain)) => {
            (math[0] - plain[0]).abs() > 1.0 || (math[1] - plain[1]).abs() > 1.0
        }
        _ => false,
    };
    let elements = pump_until_elements(&mut rt, "inline math overlays", |elements| {
        changed(&text_with(elements, "行内公式"), &control_dollar)
            && changed(&text_with(elements, "括号公式"), &control_paren)
    });
    let dollar = text_with(&elements, "行内公式");
    let paren = text_with(&elements, "括号公式");
    assert!(
        changed(&dollar, &control_dollar),
        "inline $…$ math renders as an overlay, changing layout vs escaped plain text: math={:?} control={:?}",
        dollar.text_size,
        control_dollar.text_size
    );
    assert!(
        changed(&paren, &control_paren),
        "inline \\(...\\) math renders as an overlay, changing layout vs escaped plain text: math={:?} control={:?}",
        paren.text_size,
        control_paren.text_size
    );
    assert!(
        dollar
            .text
            .as_deref()
            .unwrap()
            .contains("$a^2 + b^2 = c^2$"),
        "preview keeps the raw inline TeX source readable"
    );
    assert!(
        paren.text.as_deref().unwrap().contains(r"\(e^{i\pi}+1=0\)"),
        "preview keeps the raw inline TeX source readable"
    );

    // Plain document keeps the built-in Markdown path; heading and prose stay visible.
    assert_eq!(text_exact(&elements, "数学公式").role, "heading");
    let price = text_with(&elements, "价格");
    assert!(price.text.as_deref().unwrap().contains("$5.00"));
    assert_eq!(
        price.text_size, control_price.text_size,
        "price stays plain text with control geometry: price={:?} control={:?}",
        price.text_size, control_price.text_size
    );
    assert!(
        elements.iter().all(|element| {
            !(element.role == "img"
                && element
                    .accessible_name
                    .as_deref()
                    .or(element.label.as_deref())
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
                    .is_some_and(|t| t.contains("E = mc^2") || t.contains("F = ma")))
        }),
        "```math/```latex fences render as math, not code fallback"
    );
    assert_eq!(rt.state.session.source(), source);

    // Editor source page still shows the untouched raw TeX.
    rt.click_by_role("button", strings::SOURCE);
    pump(&mut rt);
    assert_eq!(textbox_text(&rt), source);
}
