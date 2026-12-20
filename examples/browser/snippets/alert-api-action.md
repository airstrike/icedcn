### Action

```api
/// Sets the action at the top right, usually a button. The default is no
/// action.
.action(action: impl Into<View>)
```

The action is inset 8px from the inside of the border. Its messages are set on the action itself. The action is disabled when an ancestor is disabled. Pressing the action does not dismiss the alert.
