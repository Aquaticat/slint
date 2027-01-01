// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

// cSpell: ignore Hamburgefonstiv GRAD avar wght

use i_slint_core::graphics::{Rgba8Pixel, SharedPixelBuffer};
use slint_interpreter::ComponentHandle;

const WIDTH: usize = 260;
const HEIGHT: usize = 200;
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

/// A variable font's `font-weight` and `font-variations` draw the same glyph outlines as the
/// matching instance at the same design value, even when an `avar` table bends the axis.
///
/// Noto Sans maps normalized `wght` 0.6 (design 700) through `avar` to 0.61. The flat copy has no
/// `avar` table, so design 705 there is normalized 0.61, the same place in variation space.
#[test]
fn font_weight_700_draws_the_same_instance_as_font_variations() {
    if !crate::init() {
        return;
    }
    let definition = super::compile(
        r#"
        export component TestCase inherits Window {
            width: 260px;
            height: 120px;
            background: white;

            weight := Text {
                x: 4px;
                y: 4px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                font-weight: 700;
                color: black;
            }
            explicit := Text {
                x: 4px;
                y: 44px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans";
                font-size: 24px;
                font-variations: ["'wght' 700"];
                color: black;
            }
            flat := Text {
                x: 4px;
                y: 84px;
                text: "Hamburgefonstiv";
                font-family: "Noto Sans Flat Avar";
                font-size: 24px;
                font-variations: ["'wght' 705"];
                color: black;
            }

            out property <length> weight-width: weight.preferred-width;
            out property <length> explicit-width: explicit.preferred-width;
            out property <length> flat-width: flat.preferred-width;
        }
        "#,
    );
    let component = definition.create().unwrap();
    component.show().unwrap();
    let width = |name: &str| match component.get_property(name).unwrap() {
        slint_interpreter::Value::Number(value) => value,
        _ => panic!("{name} should be a length"),
    };
    assert_eq!(width("weight-width"), width("flat-width"));
    assert_eq!(width("explicit-width"), width("flat-width"));

    let image = component.window().take_snapshot().unwrap();
    let width = image.width() as usize;
    let row = |index: usize| {
        &image.as_slice()[index * ROW_HEIGHT * width..(index + 1) * ROW_HEIGHT * width]
    };
    assert!(
        nearly_same_row(row(0), row(2)),
        "font-weight: 700 draws a different weight than measured"
    );
    assert!(
        nearly_same_row(row(1), row(2)),
        "font-variations wght 700 draws a different weight than measured"
    );
    component.hide().unwrap();
}

/// `GRAD` thickens glyphs without changing their advance widths.
#[test]
fn font_variations_change_weight_without_changing_width() {
    if !crate::init() {
        return;
    }
    let definition = super::compile(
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
    assert_eq!((image.width(), image.height()), (WIDTH as u32, HEIGHT as u32));
    let width = image.width() as usize;
    assert!(
        ink(&image, 1) > ink(&image, 0),
        "GRAD 150 should draw thicker glyphs at the same width"
    );
    assert_eq!(
        &image.as_slice()[2 * ROW_HEIGHT * width..3 * ROW_HEIGHT * width],
        &image.as_slice()[3 * ROW_HEIGHT * width..4 * ROW_HEIGHT * width],
        "a font without the GRAD axis draws as before"
    );
    component.hide().unwrap();
}
