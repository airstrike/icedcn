use browser::component::glyphs::GlyphsPage;
use iced::Size;
use iced_test::{Simulator, simulator};
#[cfg(debug_assertions)]
use icedcn::widget::glyphs;
use icedcn::{Point, Theme};

#[test]
fn revisit_and_change_controls_without_rebuilding_the_images() {
    let mut page = GlyphsPage::new(0);
    let _ = page.on_visible();
    let theme = Theme::light();
    #[cfg(debug_assertions)]
    let bakes = glyphs::counts().bakes;

    for width in [638., 288.] {
        let _ = page.on_visible();
        let size = Size::new(width, 520.);
        let mut presets = Simulator::with_size(
            Default::default(),
            size,
            page.docs_preview("characters", &theme),
        );
        for label in ["Stars", "Binary", "Custom", "Blocks"] {
            let bounds = presets.find(label).unwrap().bounds();
            assert!(bounds.x >= 0. && bounds.x + bounds.width <= width);
            presets.click(label).unwrap();
            presets.draw(&theme);
            if label == "Custom" {
                presets.find("  .:-=+*#@").unwrap();
            }
        }

        let mut animation = Simulator::with_size(
            Default::default(),
            size,
            page.docs_preview("animation", &theme),
        );
        animation.draw(&theme);
        animation.find("Pause").unwrap();
        animation.point_at(Point::new(width / 2., 185.));
        let _ = animation.simulate(simulator::click());
        animation.draw(&theme);
        animation.click("Play").unwrap();
        animation.draw(&theme);
        animation.find("Pause").unwrap();
    }

    #[cfg(debug_assertions)]
    assert_eq!(glyphs::counts().bakes, bakes);
}
