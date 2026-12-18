## Sharing state across screens

In [Receipts](https://icedcn.airstrike.fyi/examples/receipts), create a sale, save it, then select **Edit**. The form opens with the first field focused.

Follow `Message::StartEdit` in [sale.rs](https://github.com/airstrike/icedcn/blob/master/examples/browser/src/examples/receipts/sale.rs). A single `Action` pairs the instruction to switch screens with an iced task to move keyboard focus. This pattern comes from [iced_receipts](https://github.com/airstrike/iced_receipts).

## Run locally

From an icedcn checkout:

```sh
cargo run -p browser
```

Choose **Examples → Receipts**. The implementation lives in `examples/browser/src/examples/receipts.rs` and its sibling `receipts/` directory. For setting up your own application, start with [Installation](icedcn://guide/installation); for adapting widget state and messages, read [Components](icedcn://guide/components).
