### Trigger

```api
/// Makes `child` toggle the collapsible when pressed. The child's own
/// `on_press` message is still published.
.trigger(child: impl Into<View>) -> collapsible::Trigger

/// Returns a chevron that turns from right to down as the collapsible opens.
/// It is drawn in the inherited text color.
.indicator() -> collapsible::Indicator

/// Sets the square bounds of the chevron. The default is 16px.
.size(size: impl Into<Pixels>)

/// Sets the duration of the turn. `Duration::ZERO` turns it at once. The
/// default is 150ms.
.duration(duration: Duration)
```

Use a `button(..)` as the child for a trigger that can be focused and pressed with Enter or Space. A trigger does not toggle when the root or the child is disabled. Place `c.indicator()` inside the trigger. The chevron changes with the open state without application messages.
