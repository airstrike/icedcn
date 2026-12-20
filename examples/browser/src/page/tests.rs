use super::{SnippetViewer, api, heading_for, snippet};
use iced::widget::column;
use iced_test::Simulator;
use icedcn::Theme;
use icedcn::widget::markdown;

#[test]
fn article_and_example_headings_share_the_responsive_type_scale() {
    let theme = Theme::light();
    let mut viewer = SnippetViewer::new((&theme).into(), &theme);
    let items = markdown::parse(
        "## Usage\n\nA `badge` with an icon.\n\n### Properties\n\n| Name |\n| --- |\n| Kind |",
    )
    .collect();

    for (width, body) in [
        (1280., 15.),
        (767., 16.875),
        (639., 18.9),
        (640., 16.875),
        (768., 15.),
    ] {
        viewer.set_width(width);
        if width == 639. {
            let dark = Theme::dark();
            viewer.set_theme((&dark).into(), dark);
        }
        let settings = &viewer.settings;
        assert!((settings.text_size.0 - body).abs() < 0.001);
        assert!((settings.style.inline_code_size.0 - body * 0.85).abs() < 0.001);

        let content = column![
            heading_for(settings.text_size.0, 0, "With Icon"),
            heading_for(settings.text_size.0, 1, "Badge"),
            snippet(0, &items, &viewer).compose(),
        ];
        let mut ui = Simulator::with_size(Default::default(), [width, 500.], content);
        for (label, height) in [
            ("With Icon", body * 1.25 * 1.4),
            ("Usage", body * 1.25 * 1.4),
            ("A badge with an icon.", body * 1.75),
            ("Badge", body * 1.125 * 1.45),
            ("Properties", body * 1.125 * 1.45),
            ("Kind", body * 1.5),
        ] {
            let actual = ui.find(label).expect(label).bounds().height;
            assert!(
                (actual - height).abs() < 0.01,
                "{label} at {width}px: {actual} vs {height}"
            );
        }
    }
}

#[test]
fn api_blocks_keep_one_line_per_description_path_and_signature_line() {
    let items: Vec<_> = markdown::parse(include_str!("../../snippets/avatar-api-image.md"))
        .map(api::prepare)
        .collect();
    let Some(markdown::Item::CodeBlock {
        language, lines, ..
    }) = items
        .iter()
        .find(|item| matches!(item, markdown::Item::CodeBlock { .. }))
    else {
        panic!("no api block");
    };
    assert_eq!(language.as_deref(), Some(api::LANGUAGE));
    // Four descriptions, three `image::Handle::` paths, 1 + 1 + 1 + 5 signature lines.
    assert_eq!(lines.len(), 4 + 3 + 8);
}
