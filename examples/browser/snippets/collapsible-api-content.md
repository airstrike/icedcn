### Content

```api
/// Returns `child` while the collapsible is open and an empty space while it
/// is closed.
.content(child: impl Into<View>) -> View
```

The child is removed on closing. A nested collapsible or an uncontrolled input therefore starts from its default when reopened. Keep values in the application state and use controlled widgets when they must persist.

For content that must stay mounted, return the child directly and use `c.is_open()` to choose its presentation. A closed `c.content(..)` has zero size, but the parent column's spacing remains. Put the gap in the content's top padding instead.

Collapsible opens and closes without animation. The chevron in the File Tree example is animated separately.
