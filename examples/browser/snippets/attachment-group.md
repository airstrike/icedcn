```rust
use crate::icon;
use iced::widget::image;
use iced::{ContentFit, Widget};
use icedcn::View;
use icedcn::core::oklch;
use icedcn::widget::container;
use icedcn::widget::{attachment, tooltip};
use icedcn::{Color, Theme};

fn canvas(theme: &Theme) -> Color {
    if theme.neutral.is_dark {
        theme.neutral.base
    } else {
        oklch(0.98, 0.0, 0.0)
    }
}

let preview = image(workspace)
    .width(40)
    .height(40)
    .content_fit(ContentFit::Cover)
    .border_radius(10);
let files: [(_, _, View<'_, Message>); 4] = [
    (
        "briefing-notes.pdf",
        "PDF · 1.4 MB",
        icon::file_text()
            .size(16)
            .selectable(false)
            .into(),
    ),
    (
        "workspace.png",
        "PNG · 820 KB",
        preview.boxed().into(),
    ),
    (
        "customers.csv",
        "CSV · 18 KB",
        icon::table().size(16).selectable(false).into(),
    ),
    (
        "renderer.rs",
        "Rust · 12 KB",
        icon::file_code()
            .size(16)
            .selectable(false)
            .into(),
    ),
];

container(
    attachment::group(
        files
            .into_iter()
            .map(|(name, metadata, media)| {
                attachment(name)
                    .media(media)
                    .description(metadata)
                    .width(256)
                    .action(tooltip(
                        attachment::action(
                            icon::x().size(12).selectable(false),
                        )
                        .on_press(Message::Remove(name)),
                        format!("Remove {name}"),
                    ))
                    .into()
            }),
    )
    .fade_to(canvas),
)
.width(iced::Fill)
.max_width(384)
.padding([48, 0])
```
