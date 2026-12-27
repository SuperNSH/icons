---
title: Like Button
summary: A button that swaps its icon and color when pressed.
---

## The screen

```tsx
import { mount, signal, View } from "nsh";
import { Icon } from "supernsh-icons";
import { lucideHeart, lucideStar } from "supernsh-icons-lucide";

function App() {
  const liked = signal(false);
  return (
    <View class="flex-1 items-center justify-center bg-background">
      <View role="button" accessibilityLabel="Like" onPress={() => liked.set(!liked())}>
        <Icon icon={liked() ? lucideStar : lucideHeart} size={48} color={liked() ? "#16a34a" : "#e11d48"} />
      </View>
    </View>
  );
}

mount(App);
```
```rust
use nsh_core::prelude::*;
use supernsh_icons::ui;
use supernsh_icons_lucide as lucide;

pub fn like_button() -> impl IntoElement {
    let liked = signal(false);
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .style_with(|style| match tokens().color("background") {
            Some(background) => style.bg(background),
            None => style,
        })
        .child(
            view()
                .role(AccessibilityRole::Button)
                .label("Like")
                .on_press(move || liked.update(|liked| *liked = !*liked))
                .child(
                    ui::icon()
                        .icon(move || {
                            ui::IconData::from(if liked.get() { lucide::STAR } else { lucide::HEART })
                        })
                        .size(48.0)
                        .color(move || {
                            Some(Hsla::from(rgb(if liked.get() { 0x16a34a } else { 0xe11d48 })))
                        }),
                ),
        )
}
```

Full apps are in [examples/tsx-app](https://github.com/SuperNSH/icons/blob/master/examples/tsx-app/App.tsx) and [examples/rust-app](https://github.com/SuperNSH/icons/blob/master/examples/rust-app/src/lib.rs).
