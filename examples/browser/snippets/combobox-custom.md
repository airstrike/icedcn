```rust
use icedcn::widget::combobox;

fn countries<'a, Message: 'a>(
    entries: &[(&'a str, &'a str, &str)],
) -> combobox::Combobox<'a, Message> {
    let items = entries.iter().map(|&(code, name, continent)| {
        combobox::item(code, name).description(format!("{continent} ({code})"))
    });
    combobox::options(items)
        .placeholder("Search countries...")
        .empty("No countries found.")
}
```
