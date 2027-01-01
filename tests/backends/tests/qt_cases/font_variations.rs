// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

// cSpell: ignore Hamburgefonstiv GRAD avar wght

use slint::{Rgba8Pixel, SharedPixelBuffer};

const WIDTH: usize = 260;
const HEIGHT: usize = 320;
const ROW_HEIGHT: usize = 40;

/// Counts how dark a horizontal text row is: more ink means thicker glyphs.
fn ink(image: &SharedPixelBuffer<Rgba8Pixel>, row: usize) -> usize {
    let width = image.width() as usize;
    image.as_slice()[row * ROW_HEIGHT * width..(row + 1) * ROW_HEIGHT * width]
        .iter()
        .map(|pixel| (255 - pixel.r) as usize)
        .sum()
}

/// Two rows draw the same glyph outlines; the two font files can round an antialiased pixel one
/// step apart.
fn nearly_same_row(a: &[Rgba8Pixel], b: &[Rgba8Pixel]) -> bool {
    let differing = a.iter().zip(b).filter(|(left, right)| left != right).count();
    let max_difference = a
        .iter()
        .zip(b)
        .flat_map(|(left, right)| {
            [
                left.r.abs_diff(right.r),
                left.g.abs_diff(right.g),
                left.b.abs_diff(right.b),
                left.a.abs_diff(right.a),
            ]
        })
        .max()
        .unwrap_or(0);
    differing <= 4 && max_difference <= 1
}

/// The Qt backend draws the same weight the layout measured, including an axis an `avar` table
/// remaps, and `GRAD` thickens glyphs without changing their advance widths.
#[satchel::test]
fn font_variations_draw_at_measured_axes() {
    slint::slint! {
        #[edition = "1.20"]
        import "../screenshots/fonts/NotoSans-Regular.ttf";
        import "../screenshots/fonts/NotoSans-FlatAvar.ttf";
        import "../screenshots/fonts/RobotoFlex-Subset.ttf";

        export component TestCase inherits Window {
            width: 260px;
            height: 320px;
            background: white;

            weight-400 := Text {
                x: 4px;
                y: 4px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                font-weight: 400;
                color: black;
            }
            weight-700 := Text {
                x: 4px;
                y: 44px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                font-weight: 700;
                color: black;
            }
            explicit-700 := Text {
                x: 4px;
                y: 84px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                font-variations: ["'wght' 700"];
                color: black;
            }
            // Noto Sans 700 through avar normalizes to 9995/16384; no avar reaches that at 705.02.
            flat-705 := Text {
                x: 4px;
                y: 124px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans Flat Avar";
                font-size: 24px;
                font-variations: ["'wght' 705.02"];
                color: black;
            }
            grad-base := Text {
                x: 4px;
                y: 164px;
                text: "Hamburgefonstiv";
                font-family: "Roboto Flex";
                font-size: 24px;
                color: black;
            }
            grad := Text {
                x: 4px;
                y: 204px;
                text: "Hamburgefonstiv";
                font-family: "Roboto Flex";
                font-size: 24px;
                font-variations: ["'GRAD' 150"];
                color: black;
            }
            no-axis-base := Text {
                x: 4px;
                y: 244px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                color: black;
            }
            no-axis-grad := Text {
                x: 4px;
                y: 284px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                font-variations: ["'GRAD' 150"];
                color: black;
            }

            out property <length> weight-700-width: weight-700.preferred-width;
            out property <length> explicit-700-width: explicit-700.preferred-width;
            out property <length> flat-705-width: flat-705.preferred-width;
            out property <length> grad-base-width: grad-base.preferred-width;
            out property <length> grad-width: grad.preferred-width;
            out property <length> no-axis-base-width: no-axis-base.preferred-width;
            out property <length> no-axis-grad-width: no-axis-grad.preferred-width;
        }
    }

    let ui = TestCase::new().unwrap();
    ui.show().unwrap();
    assert_eq!(ui.get_weight_700_width(), ui.get_flat_705_width());
    assert_eq!(ui.get_explicit_700_width(), ui.get_flat_705_width());
    assert_eq!(ui.get_grad_base_width(), ui.get_grad_width());
    assert_eq!(ui.get_no_axis_base_width(), ui.get_no_axis_grad_width());

    let image = ui.window().take_snapshot().unwrap();
    assert_eq!((image.width(), image.height()), (WIDTH as u32, HEIGHT as u32));
    let width = image.width() as usize;
    let row = |index: usize| {
        &image.as_slice()[index * ROW_HEIGHT * width..(index + 1) * ROW_HEIGHT * width]
    };
    assert!(row(1) != row(0), "font-weight: 700 should draw thicker glyphs");
    assert!(
        nearly_same_row(row(1), row(3)),
        "font-weight: 700 draws a different weight than measured"
    );
    assert!(
        nearly_same_row(row(2), row(3)),
        "font-variations wght 700 draws a different weight than measured"
    );
    assert!(
        ink(&image, 5) > ink(&image, 4),
        "GRAD 150 should draw thicker glyphs at the same width"
    );
    assert!(row(6) == row(7), "a font without the GRAD axis draws as before");
    ui.hide().unwrap();
}
