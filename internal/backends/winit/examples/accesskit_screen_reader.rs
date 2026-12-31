// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

//! Small window with a button, a text and a slider for the AT-SPI test.

use slint::ComponentHandle;

slint::slint! {
    #[edition = "1.20"]
    import { Button, Slider } from "std-widgets.slint";

    export component ProbeWindow inherits Window {
        title: "AccessKit probe";
        width: 320px;
        height: 220px;
        in-out property <string> message: "Before";
        in-out property <float> level: 42.0;

        VerticalLayout {
            padding: 12px;
            spacing: 8px;
            Text {
                text: root.message;
                accessible-role: text;
                accessible-label: root.message;
            }
            Button {
                text: "Press me";
                clicked => {
                    root.message = "After";
                    root.level = 73.0;
                }
            }
            Slider {
                minimum: 0;
                maximum: 100;
                value <=> root.level;
                accessible-label: "Level";
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = ProbeWindow::new()?;
    app.run()
}
