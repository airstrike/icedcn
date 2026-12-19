```rust
use icedcn::View;
use icedcn::widget::{field, radio_group};
use icedcn::{Fill, Horizontal};

fn environment<'a, Message: Clone + 'static>() -> View<'a, Message> {
    let environments = [
        (
            "kubernetes",
            "Kubernetes",
            "Run GPU workloads on a K8s cluster.",
        ),
        (
            "vm",
            "Virtual Machine",
            "Access a cluster to run GPU workloads.",
        ),
    ];
    field::set(
        field::label("Compute Environment"),
        Some("Select the compute environment for your cluster."),
        radio_group(move |g| {
            field::group(environments.map(|(id, name, detail)| {
                field(g.item(id))
                    .width(Fill)
                    .orientation(Horizontal)
                    .control_last()
                    .label(name)
                    .description(detail)
                    .card()
            }))
            .width(320)
            .spacing(8)
        })
        .default_value("kubernetes"),
    )
    .max_width(320.)
    .into()
}
```
