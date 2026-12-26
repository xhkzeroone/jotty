# Tabs

A window can hold several tabs. Each tab is a terminal of its own, with
its own shell, history, selection, search, vi mode and hints; only the
tab shown is drawn, and the others keep running.

## Opening, switching and closing

| Shortcut | Action |
| --- | --- |
| Ctrl+Shift+T | New tab after the one shown, in its current directory |
| Ctrl+Shift+W | Close the tab shown |
| Ctrl+Tab, Ctrl+PageDown | Next tab |
| Ctrl+Shift+Tab, Ctrl+PageUp | Previous tab |
| Alt+1 … Alt+9 | Go to the first to ninth tab (past the last, the last one) |
| Ctrl+Shift+PageUp / PageDown | Move the tab shown left or right |

All of them can be changed or unbound; see [Keybinds](keybinds.md) for the
action names (`new_tab`, `close_tab`, `next_tab`, `previous_tab`,
`move_tab_left`, `move_tab_right`, `tab_1` to `tab_9`). Unbind the Alt keys
if a program needs Alt+digit:

```toml
[keybinds]
tab_1 = []
tab_2 = []
```

With the mouse, on the tab bar:

- click a tab to show it,
- middle click a tab to close it,
- drag a tab left or right to move it,
- click `+` to open a tab,
- turn the wheel to go through the tabs.

A new tab opens in the directory of what runs in the foreground of the tab
shown, as a new window does (Ctrl+Shift+N): the shell's, or that of the
program it runs. It runs `terminal.shell`, even in a window opened with a
command (`jotty -e`).

When the shell of a tab exits, the tab closes; when the last tab closes,
so does the window. Closing a tab in which a program still runs asks
first, and so does closing a window with such a tab, unless
`window.confirm_close` is off.

## The tab bar

Each tab shows the title its program set (as shells do with their prompt,
and programs such as Vim), or the name of the program in its foreground
when it set none. A tab that had output while it wasn't shown gets a dot
where its close button goes, until it is shown. The window's title is the
title of the tab shown.

| Key | Default | Description |
| --- | --- | --- |
| `tab_bar` | `"auto"` | When to show the bar: `"auto"` once the window has two tabs, `"always"`, or `"never"`; the keys still switch tabs without it |
| `tab_bar_position` | `"top"` | `"top"` or `"bottom"` |

```toml
[window]
tab_bar = "always"
tab_bar_position = "bottom"
```

The bar takes its colors from the theme, in the style of Windows 11: the
bar is a shade darker than the window's background (lighter themes, a
shade of gray), the tab shown is a card of the background with rounded
corners joined to the terminal, the tab under the pointer gets a lighter
shade, and the dot of new output is palette color 4 (blue). Both options
apply to open windows when the config is reloaded.

## Tabs in the title bar

```toml
[window]
decorations = "tabs"
```

With `decorations = "tabs"`, jotty draws the window's title bar itself
instead of the desktop: the tab bar is the title bar, always shown at the
top, with the minimize, maximize and close buttons beside the tabs.

- Drag the empty part of the bar to move the window, double click it to
  maximize the window or give it back its size, and right click it for
  the window menu.
- Drag the window's edges and corners to resize it; a thin line goes
  around the window, except when it is maximized or tiled.
- Fullscreen hides the bar.

On KDE, the buttons are those of the window decoration (System Settings,
Colors & Themes, Window Decorations, Titlebar Buttons), on the side it
puts them, from `~/.config/kwinrc`: minimize, maximize and close are
drawn, other buttons left out. They look like Breeze's with the Breeze
decoration, and like Windows 11's with any other; elsewhere, Windows 11's
three buttons go on the right. Changing them in KDE shows once the config
is reloaded.

The compositor must agree to let jotty draw its decorations: KDE and GNOME
do. One that insists on drawing its own keeps them, and the tab bar stays
below its title bar. Changing `decorations` applies to open windows when
the config is reloaded.

## Limits

- Tabs can't be dragged out of their window or into another one.
- When the tabs don't fit, they shrink to a few cells and the last ones
  are left out of the bar; the keys still reach them.
- Desktop notifications, the bell and finished-command notifications of a
  tab not shown are handled as those of the window: they show only while
  the window isn't focused.
- Windows opened by another jotty with [single instance](single-instance.md)
  are windows, not tabs.
- A title bar jotty draws has no shadow and square corners.
