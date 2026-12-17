use iced::widget::{rich_text, span};
use iced::{Fill, Widget};
use icedcn::theme::text::muted;
use icedcn::widget::{Field, Input};
use icedcn::widget::{
    button, checkbox, column, field, input, radio_group, row, select, separator, switch, text,
    textarea,
};
use icedcn::{Horizontal, View};

pub(super) fn credentials<'a, Message: Clone + 'a>(text_size: f32) -> View<'a, Message> {
    field::group![
        field(input("Max Leiter").width(Fill).text_size(text_size))
            .label("Username")
            .description("Choose a unique username for your account."),
        field(
            input("••••••••")
                .width(Fill)
                .text_size(text_size)
                .secure(true),
        )
        .label("Password")
        .description("Must be at least 8 characters long.")
        .description_above(),
    ]
    .width(320)
    .into()
}

pub(super) fn feedback<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(textarea("Your feedback helps us improve..."))
        .label("Feedback")
        .description("Share your thoughts about our service.")
        .width(320)
        .into()
}

pub(super) fn department<'a, Message: Clone + 'static>() -> View<'a, Message> {
    let options = [
        ("engineering", "Engineering"),
        ("design", "Design"),
        ("marketing", "Marketing"),
        ("sales", "Sales"),
        ("support", "Customer Support"),
        ("hr", "Human Resources"),
        ("finance", "Finance"),
        ("operations", "Operations"),
    ];
    field(
        select(options.map(|(id, name)| select::item(id, name)))
            .placeholder("Choose department")
            .width(Fill),
    )
    .label("Department")
    .description("Select your department or area of work.")
    .width(320)
    .into()
}

pub(super) fn address<'a, Message: Clone + 'a>(text_size: f32) -> View<'a, Message> {
    let address = |label, hint| {
        field(input(hint).width(Fill).text_size(text_size))
            .label(label)
            .width(Fill)
    };
    field::set(
        field::legend("Address Information"),
        Some("We need your address to deliver your order."),
        field::group![
            address("Street Address", "123 Main St"),
            row![address("City", "New York"), address("Postal Code", "90502")]
                .width(Fill)
                .spacing(16),
        ],
    )
    .max_width(384.)
    .into()
}

pub(super) fn authentication<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(switch())
        .orientation(Horizontal)
        .control_last()
        .label("Multi-factor authentication")
        .into()
}

pub(super) fn environment<'a, Message: Clone + 'static>() -> View<'a, Message> {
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
                    .width(iced::Fill)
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

pub(super) fn devices<'a, Message: Clone + 'a>() -> View<'a, Message> {
    let devices = [
        "Hard disks",
        "External disks",
        "CDs, DVDs, and iPods",
        "Connected servers",
    ];
    let items = field::group(devices.map(|name| {
        field(checkbox())
            .orientation(Horizontal)
            .label(text::small(name))
    }))
    .spacing(12);
    field::group![
    field::set(field::label("Show these items on the desktop"),
        Some("Select the items you want to show on the desktop."), items),
    separator(),
    field(checkbox().default_checked(true)).orientation(Horizontal).label("Sync Desktop & Documents folders")
        .description("Your Desktop & Documents folders are being synced with iCloud Drive. You can access them from other devices."),
].width(320).into()
}

pub(super) fn plans<'a, Message: Clone + 'static>() -> View<'a, Message> {
    let plans = [
        ("monthly", "Monthly ($9.99/month)"),
        ("yearly", "Yearly ($99.99/year)"),
        ("lifetime", "Lifetime ($299.99)"),
    ];
    field::set(
        field::label("Subscription Plan"),
        Some("Yearly and lifetime plans offer significant savings."),
        radio_group(move |g| {
            field::group(plans.map(|(id, name)| {
                field(g.item(id))
                    .orientation(Horizontal)
                    .label(text::small(name))
            }))
            .spacing(8)
        })
        .default_value("monthly"),
    )
    .max_width(320.)
    .into()
}

pub(super) fn notifications<'a, Message: Clone + 'a>(manage: Message) -> View<'a, Message> {
    let description = rich_text([
        span("Get notified when tasks you've created have updates. "),
        span("Manage tasks").link(()).underline(true),
    ])
    .size(14)
    .line_height(1.5)
    .width(Fill)
    .style(|theme| muted(theme).into())
    .on_link_click(move |()| manage.clone())
    .boxed();
    let notifications = field::group(["Push notifications", "Email notifications"].map(|name| {
        field(checkbox())
            .orientation(Horizontal)
            .label(text::small(name))
    }))
    .spacing(12);
    field::group![
    column![field::label("Responses"),
        text::muted("Get notified when ChatGPT responds to requests that take time, like research or image generation.").line_height(1.5),
    ].width(Fill).spacing(8),
    field(checkbox().default_checked(true).disabled(true)).orientation(Horizontal).label(text::muted("Push notifications")),
    separator(),
    column![field::label("Tasks"), description].width(Fill).spacing(8),
    notifications,
].width(320).into()
}

pub(super) fn payment<'a, Message: Clone + 'static>(
    required: impl Fn(&'static str, &'static str) -> Field<Input<'a, Message>>,
    submit: Message,
) -> View<'a, Message> {
    let date = |range: std::ops::RangeInclusive<u16>, hint| {
        select(range.map(|n| {
            let label = format!("{n:02}");
            select::item(label.clone(), label)
        }))
        .placeholder(hint)
        .width(Fill)
    };
    column![
        field::set(
            field::legend("Payment Method"),
            Some("All transactions are secure and encrypted"),
            field::group![
                required("Name on Card", "Evil Rabbit"),
                required("Card Number", "1234 5678 9012 3456")
                    .description("Enter your 16-digit card number"),
                row![
                    field(date(1..=12, "MM")).label("Month").width(Fill),
                    field(date(2024..=2029, "YYYY")).label("Year").width(Fill),
                    required("CVV", "123").width(Fill)
                ]
                .width(Fill)
                .spacing(16),
            ]
        ),
        separator(),
        field::set(
            field::legend("Billing Address"),
            Some("The billing address associated with your payment method"),
            field(checkbox().default_checked(true))
                .orientation(Horizontal)
                .label(text::small("Same as shipping address"))
        ),
        field(textarea("Add any additional comments")).label("Comments"),
        row![
            button("Submit").on_press(submit),
            button("Cancel").style(button::Outline)
        ]
        .spacing(8),
    ]
    .spacing(20)
    .width(Fill)
    .max_width(448.)
    .into()
}

pub(super) fn profile<'a, Message: Clone + 'a>(
    name: Field<Input<'a, Message>>,
    submit: Message,
) -> View<'a, Message> {
    field::set(
        field::legend("Profile"),
        Some("Fill in your profile information."),
        field::group![
            name.responsive()
                .description("Provide your full name for identification"),
            field::actions![
                button("Submit").on_press(submit),
                button("Cancel").style(button::Outline),
            ],
        ],
    )
    .max_width(512.)
    .into()
}
