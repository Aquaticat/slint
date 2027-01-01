// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

mod cases;

use i_slint_core::graphics::{Rgba8Pixel, SharedPixelBuffer};
use slint_interpreter::ComponentHandle;

fn init() -> bool {
    test_renderers::femtovg::init().is_some()
}

// cSpell: ignore Hamburgefonstiv GRAD
/// Counts how dark a horizontal text row is: more ink means thicker glyphs.
fn ink(image: &SharedPixelBuffer<Rgba8Pixel>, row: usize, row_height: usize) -> usize {
    let width = image.width() as usize;
    image.as_slice()[row * row_height * width..(row + 1) * row_height * width]
        .iter()
        .map(|pixel| (255 - pixel.r) as usize)
        .sum()
}

#[test]
fn font_variations_change_weight_without_changing_width() {
    if !init() {
        return;
    }
    const WIDTH: u32 = 260;
    const HEIGHT: u32 = 200;
    const ROW_HEIGHT: usize = 40;

    let definition = cases::compile(
        r#"
        export component TestCase inherits Window {
            width: 260px;
            height: 200px;
            background: white;

            out property <length> base-width: base.preferred-width;
            out property <length> grad-width: grad.preferred-width;
            out property <length> no-axis-base-width: no-axis-base.preferred-width;
            out property <length> no-axis-grad-width: no-axis-grad.preferred-width;

            base := Text {
                x: 4px;
                y: 4px;
                text: "Hamburgefonstiv";
                font-family: "Roboto Flex";
                font-size: 24px;
                color: black;
            }
            grad := Text {
                x: 4px;
                y: 44px;
                text: "Hamburgefonstiv";
                font-family: "Roboto Flex";
                font-size: 24px;
                color: black;
                font-variations: ["'GRAD' 150"];
            }
            no-axis-base := Text {
                x: 4px;
                y: 84px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                color: black;
            }
            no-axis-grad := Text {
                x: 4px;
                y: 124px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                color: black;
                font-variations: ["'GRAD' 150"];
            }
        }
        "#,
    );
    let component = definition.create().unwrap();
    component.show().unwrap();
    let property = |name: &str| match component.get_property(name).unwrap() {
        slint_interpreter::Value::Number(value) => value,
        _ => panic!("{name} should be a length"),
    };
    assert_eq!(property("base-width"), property("grad-width"));
    assert_eq!(property("no-axis-base-width"), property("no-axis-grad-width"));

    let image = component.window().take_snapshot().unwrap();
    assert_eq!((image.width(), image.height()), (WIDTH, HEIGHT));
    let width = image.width() as usize;
    assert!(
        ink(&image, 1, ROW_HEIGHT) > ink(&image, 0, ROW_HEIGHT),
        "GRAD 150 should draw thicker glyphs at the same width"
    );
    assert_eq!(
        &image.as_slice()[2 * ROW_HEIGHT * width..3 * ROW_HEIGHT * width],
        &image.as_slice()[3 * ROW_HEIGHT * width..4 * ROW_HEIGHT * width],
        "a font without the GRAD axis draws as before"
    );
    component.hide().unwrap();
}
