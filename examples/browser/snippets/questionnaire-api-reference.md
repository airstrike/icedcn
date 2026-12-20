## API Reference

### `questionnaire(items)`

```api
/// Creates an uncontrolled form with one question per step. The items are
/// shown in order. A form without items has no controls.
questionnaire(
    items: impl IntoIterator<Item = questionnaire::Item>,
) -> Questionnaire

/// Sets the name of the initial item of an uncontrolled form. The default is
/// the first enabled item.
.default_item(item: impl Into<String>)

/// Sets the active item of a controlled form by name. Navigation publishes
/// the message from `.on_item_change(..)` without changing the item.
.item(item: impl Into<String>)

/// Sets the message published with the name of the item to show.
.on_item_change(on_change: impl Fn(String) -> Message)

/// Sets the initial answers of an uncontrolled form, such as a saved draft.
.default_answers(answers: Answers)

/// Sets the answers of a controlled form. After each edit the message from
/// `.on_answers_change(..)` is published with the complete new map.
.answers(answers: Answers)

/// Sets the message published with the complete map of answers after each
/// edit.
.on_answers_change(on_change: impl Fn(Answers) -> Message)

/// Sets the keys that select choices: `Shortcuts::Letters`,
/// `Shortcuts::Numbers` or `Shortcuts::None`. Each key is drawn beside its
/// choice. The default is `Shortcuts::None`.
.shortcuts(shortcuts: Shortcuts)

/// Adds a Skip button to optional items other than the last. A skipped item
/// is stored with `skipped` set to `true`. The default is `false`.
.allow_skip(allow: bool)

/// Adds an outline button with this label. Pressing it restores the default
/// answers and returns to the default item.
.reset_action(label: impl Into<String>)

/// Sets the message published after a reset.
.on_reset(on_reset: impl Fn() -> Message)

/// Disables the Next and Submit buttons while the current item has no answer.
/// The default is `false`.
.block_unanswered(block: bool)

/// Sets the label of the button on the last item. The default is "Submit".
.submit_label(label: impl Into<String>)

/// Sets a check run over the answers of all enabled items on submission. An
/// `Invalid` contains the item to return to and the message to show below it.
.validate(validate: impl Fn(&Answers) -> Option<Invalid>)

/// Sets the message published with the answers of all enabled items on
/// submission.
.on_submit(on_submit: impl Fn(Answers) -> Message)

/// Disables every control. A disabled ancestor also disables the form.
.disabled(disabled: bool)

/// Fades each new item in and raises it 8px over 300ms. The default is
/// `false`.
.animated(animate: bool)

/// Replaces the progress line above the item. The closure receives the
/// one-based position among enabled items and their total. The default is
/// "Question 1 of 3" in muted 12px text.
.progress(progress: impl Fn(Progress) -> impl Into<View>)

/// Removes the progress line.
.hide_progress()
```

A required item must be answered before proceeding with Next. On submission the first unanswered required item is shown with the message "Please answer this question."

### `questionnaire::item(name, title)`

```api
/// Creates an item. Its answer is stored under `name`.
questionnaire::item(
    name: impl Into<String>,
    title: impl Into<String>,
) -> questionnaire::Item

/// Sets the choices. They are drawn as radio buttons or as checkboxes when
/// multiple answers are allowed.
.choices(choices: impl IntoIterator<Item = Choice>)

/// Adds a muted description below the title.
.description(description: impl Into<String>)

/// Marks the item as required. The default is `false`.
.required(required: bool)

/// Allows several choices to be selected. The default is `false`.
.multiple(multiple: bool)

/// Adds a text input for a freeform answer. The placeholder is drawn in the
/// empty input. The label is drawn there when the placeholder is empty.
.input(label: impl Into<String>, placeholder: impl Into<String>)

/// Sets the condition under which the item is asked. A disabled item is left
/// out of progress, validation and submission.
.enabled_when(predicate: impl Fn(&Answers) -> bool)
```

### `questionnaire::choice(value, label)`

```api
/// Creates a choice. `value` is stored in the answer when it is selected.
questionnaire::choice(
    value: impl Into<String>,
    label: impl Into<String>,
) -> questionnaire::Choice

/// Adds a muted description below the label.
.description(text: impl Into<String>)
```

`Answers` is a `BTreeMap<String, Answer>`. An `Answer` contains the selected `choices`, the freeform `text` and whether the item was `skipped`.
