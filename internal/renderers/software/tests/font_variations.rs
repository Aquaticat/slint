// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

// cSpell: ignore Hamburgefonstiv wdth GRAD

mod common;

use slint::{ComponentHandle, PhysicalSize, Rgb8Pixel};

const WIDTH: usize = 260;
const HEIGHT: usize = 200;
const ROW_HEIGHT: usize = 40;

/// Counts how dark a horizontal text row is: more ink means thicker glyphs.
fn ink(pixels: &[Rgb8Pixel], row: usize) -> usize {
    pixels[row * ROW_HEIGHT * WIDTH..(row + 1) * ROW_HEIGHT * WIDTH]
        .iter()
        .map(|pixel| (255 - pixel.r) as usize)
        .sum()
}

#[test]
fn font_variations_change_weight_without_changing_width() {
    let window = common::setup(WIDTH as u32, HEIGHT as u32);

    slint::slint! {
        #[edition = "1.20"]
        export component TestCase inherits Window {
            width: 260px;
            height: 200px;
            background: white;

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

            out property <length> base-width: base.preferred-width;
            out property <length> grad-width: grad.preferred-width;
            out property <length> no-axis-base-width: no-axis-base.preferred-width;
            out property <length> no-axis-grad-width: no-axis-grad.preferred-width;
        }
    }

    let ui = TestCase::new().unwrap();
    ui.show().unwrap();
    window.set_size(PhysicalSize::new(WIDTH as u32, HEIGHT as u32));

    assert_eq!(ui.get_base_width(), ui.get_grad_width());
    assert_eq!(ui.get_no_axis_base_width(), ui.get_no_axis_grad_width());

    let mut pixels = vec![Rgb8Pixel::default(); WIDTH * HEIGHT];
    window.draw_if_needed(|renderer| {
        renderer.render(pixels.as_mut_slice(), WIDTH);
    });

    assert!(
        ink(&pixels, 1) > ink(&pixels, 0),
        "GRAD 150 should draw thicker glyphs at the same width"
    );
    assert_eq!(
        &pixels[2 * ROW_HEIGHT * WIDTH..3 * ROW_HEIGHT * WIDTH],
        &pixels[3 * ROW_HEIGHT * WIDTH..4 * ROW_HEIGHT * WIDTH],
        "a font without the GRAD axis draws as before"
    );
}
